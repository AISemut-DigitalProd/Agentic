use super::cache_key::{bucket_limit, search_key};
use super::extract_cache::ExtractCache;
use super::policy::FetchPolicy;
use super::preflight::policy_allows;
use super::research::{search_results, search_results_text, web_extract};
use super::search_cache::SearchCache;

pub async fn cached_search_results(
    cache: &SearchCache,
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> Result<Vec<String>, String> {
    policy_allows(endpoint, policy).await?;
    let key = search_key(endpoint, query, limit);
    let bucket = bucket_limit(limit);
    let results = cache
        .get_or_fetch(&key, || search_results(endpoint, query, bucket, policy))
        .await?;
    Ok(results.into_iter().take(limit).collect())
}

pub async fn cached_web_search_report(
    cache: &SearchCache,
    endpoint: &str,
    query: &str,
    limit: usize,
    policy: &FetchPolicy,
) -> String {
    match cached_search_results(cache, endpoint, query, limit, policy).await {
        Ok(results) => format!(
            "web_search '{query}':\n{}",
            search_results_text(query, &results)
        ),
        Err(error) => format!("web_search '{query}' error: {error}"),
    }
}

pub async fn cached_web_extract(
    cache: &ExtractCache,
    url: &str,
    policy: &FetchPolicy,
) -> Result<String, String> {
    let trimmed = url.trim();
    policy_allows(trimmed, policy).await?;
    cache
        .get_or_fetch(trimmed, || web_extract(trimmed, policy))
        .await
}

pub async fn cached_web_extract_report(
    cache: &ExtractCache,
    url: &str,
    policy: &FetchPolicy,
) -> String {
    match cached_web_extract(cache, url, policy).await {
        Ok(page) => format!("web_extract '{url}':\n{page}"),
        Err(error) => format!("web_extract '{url}' error: {error}"),
    }
}
