use super::fetch::fetch_text;
use super::page_extract::{compact_json_body, extract_title_and_links, is_http_url};
use super::policy::FetchPolicy;
use super::search_chain::search_with_fallback;

pub use super::search_chain::DDG_SEARCH_ENDPOINT;

pub const DEFAULT_SEARCH_LIMIT: u64 = 5;
pub const EMPTY_SEARCH_QUERY: &str = "web_search needs a non-empty query.";
pub const INVALID_EXTRACT_URL: &str = "web_extract: url must start with http:// or https://";
const EXTRACT_CHARS: usize = 8_000;
const JSON_EXTRACT_CHARS: usize = 16_000;
const EXTRACT_LINKS: usize = 12;
const EMPTY_QUERY: &str = "Search query is empty.";
const GATHER_GATE: &str = "GATHER GATE: no real data was retrieved. Do NOT invent, estimate or guess results. Retry once with a different, shorter query or open a known source with web_extract; if that also fails, tell the user plainly that nothing was found.";

pub async fn search_results(
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> Result<Vec<String>, String> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err(EMPTY_QUERY.into());
    }
    search_with_fallback(endpoint, trimmed, limit, policy).await
}

pub async fn web_search(
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> Result<String, String> {
    let results = search_results(endpoint, query, limit, policy).await?;
    Ok(search_results_text(query, &results))
}

pub(super) fn search_results_text(query: &str, results: &[String]) -> String {
    if results.is_empty() {
        format!("No search results for '{query}'.\n{GATHER_GATE}")
    } else {
        results.join("\n")
    }
}

pub async fn web_extract(url: &str, policy: &FetchPolicy) -> Result<String, String> {
    let trimmed = url.trim();
    let page = fetch_text(trimmed, policy).await?;
    if let Some(json) = compact_json_body(&page.body, JSON_EXTRACT_CHARS) {
        return Ok(format!("JSON response from {trimmed}:\n{json}"));
    }
    let extract = extract_title_and_links(&page.body, EXTRACT_CHARS, EXTRACT_LINKS);
    let mut result = String::new();
    if let Some(title) = extract.title {
        result.push_str(&format!("Title: {title}\n\n"));
    }
    if extract.text.is_empty() {
        result.push_str(&format!(
            "Page {trimmed} returned no readable text.\n{GATHER_GATE}"
        ));
    } else {
        result.push_str(&extract.text);
    }
    if !extract.links.is_empty() {
        result.push_str("\n\nLinks:\n");
        for (label, href) in extract.links {
            result.push_str(&format!("- [{label}] {href}\n"));
        }
    }
    Ok(result)
}

pub async fn web_search_report(
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> String {
    match web_search(endpoint, query, limit, policy).await {
        Ok(results) => format!("web_search '{query}':\n{results}"),
        Err(error) => format!("web_search '{query}' error: {error}"),
    }
}

pub async fn web_extract_report(url: &str, policy: &FetchPolicy) -> String {
    match web_extract(url, policy).await {
        Ok(page) => format!("web_extract '{url}':\n{page}"),
        Err(error) => format!("web_extract '{url}' error: {error}"),
    }
}

pub fn valid_extract_url(url: &str) -> bool {
    is_http_url(url.trim())
}
