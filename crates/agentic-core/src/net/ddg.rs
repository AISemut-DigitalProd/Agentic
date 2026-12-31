use url::Url;

use super::html_text::html_to_text;
use super::page_extract::is_http_url;
use super::search_result::format_result;

pub const MAX_SEARCH_RESULTS: usize = 10;
const RESULT_MARKER: &str = "class=\"result__a\"";
const SNIPPET_MARKER: &str = "class=\"result__snippet\"";
const HREF_OPEN: &str = "href=\"";
const DDG_HOST: &str = "duckduckgo.com";
const REDIRECT_PATH: &str = "/l";
const TARGET_KEY: &str = "uddg";
const TITLE_CHARS: usize = 140;
const SNIPPET_CHARS: usize = 220;
const MARKER_STEP: usize = 16;

pub fn unwrap_ddg_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let normalized = if trimmed.starts_with("//") {
        format!("https:{trimmed}")
    } else {
        trimmed.to_string()
    };
    redirect_target(&normalized).unwrap_or_else(|| trimmed.to_string())
}

fn redirect_target(normalized: &str) -> Option<String> {
    let url = Url::parse(normalized).ok()?;
    let host = url.host_str().unwrap_or_default();
    let is_ddg = host == DDG_HOST || host.ends_with(&format!(".{DDG_HOST}"));
    if !is_ddg || !url.path().starts_with(REDIRECT_PATH) {
        return None;
    }
    url.query_pairs()
        .filter(|(key, _)| key == TARGET_KEY)
        .map(|(_, value)| value.into_owned())
        .find(|target| is_http_url(target))
}

pub fn parse_ddg_results(html: &str, limit: usize) -> Vec<String> {
    let limit = limit.clamp(1, MAX_SEARCH_RESULTS);
    let mut results = Vec::new();
    let mut rest = html;
    while let Some(position) = rest.find(RESULT_MARKER) {
        rest = &rest[position..];
        let href = unwrap_ddg_url(result_href(rest));
        let title = result_title(rest);
        let snippet = result_snippet(rest);
        if !title.is_empty() && !href.is_empty() {
            let number = results.len() + 1;
            results.push(format_result(number, &title, &href, &snippet));
        }
        if results.len() >= limit {
            break;
        }
        rest = &rest[MARKER_STEP..];
    }
    results
}

fn result_href(rest: &str) -> &str {
    rest.find(HREF_OPEN)
        .and_then(|start| {
            let tail = &rest[start + HREF_OPEN.len()..];
            tail.find('"').map(|end| &tail[..end])
        })
        .unwrap_or_default()
}

fn result_title(rest: &str) -> String {
    rest.find('>')
        .and_then(|gt| {
            let tail = &rest[gt + 1..];
            tail.find("</a>")
                .map(|end| html_to_text(&tail[..end], TITLE_CHARS))
        })
        .unwrap_or_default()
}

fn result_snippet(rest: &str) -> String {
    rest.find(SNIPPET_MARKER)
        .and_then(|start| {
            let tail = &rest[start..];
            let gt = tail.find('>')?;
            let body = &tail[gt + 1..];
            body.find("</")
                .map(|end| html_to_text(&body[..end], SNIPPET_CHARS))
        })
        .unwrap_or_default()
}
