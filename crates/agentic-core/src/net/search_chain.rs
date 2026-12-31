use url::form_urlencoded::byte_serialize;

use super::bing_rss::{BING_RSS_ENDPOINT, parse_bing_rss_results};
use super::ddg::parse_ddg_results;
use super::fetch::fetch_text;
use super::policy::FetchPolicy;
use super::wikipedia::{WIKIPEDIA_ENDPOINT, parse_wikipedia_results};

pub const DDG_SEARCH_ENDPOINT: &str = "https://html.duckduckgo.com/html/";
const DDG_QUERY_PREFIX: &str = "?q=";
const NO_PROVIDERS: &str = "No search provider is available.";

pub type ResultParser = fn(&str, usize) -> Vec<String>;

pub struct SearchProvider {
    pub url_prefix: String,
    pub parse: ResultParser,
}

fn providers_for(endpoint: &str) -> Vec<SearchProvider> {
    let ddg = SearchProvider {
        url_prefix: format!("{endpoint}{DDG_QUERY_PREFIX}"),
        parse: parse_ddg_results,
    };
    if endpoint != DDG_SEARCH_ENDPOINT {
        return vec![ddg];
    }
    vec![
        ddg,
        SearchProvider {
            url_prefix: BING_RSS_ENDPOINT.to_string(),
            parse: parse_bing_rss_results,
        },
        SearchProvider {
            url_prefix: WIKIPEDIA_ENDPOINT.to_string(),
            parse: parse_wikipedia_results,
        },
    ]
}

pub(super) async fn search_with_fallback(
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> Result<Vec<String>, String> {
    search_through(&providers_for(endpoint), query, limit, policy).await
}

pub async fn search_through(
    providers: &[SearchProvider],
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> Result<Vec<String>, String> {
    let encoded: String = byte_serialize(query.as_bytes()).collect();
    let mut last_error = None;
    let mut answered = false;
    for provider in providers {
        match fetch_text(&format!("{}{encoded}", provider.url_prefix), policy).await {
            Ok(page) => {
                answered = true;
                let results = (provider.parse)(&page.body, limit);
                if !results.is_empty() {
                    return Ok(results);
                }
            }
            Err(error) => last_error = Some(error),
        }
    }
    match (answered, last_error) {
        (false, error) => Err(error.unwrap_or_else(|| NO_PROVIDERS.to_string())),
        _ => Ok(Vec::new()),
    }
}
