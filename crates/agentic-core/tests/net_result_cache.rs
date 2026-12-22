use std::net::IpAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agentic_core::net::{
    ExtractCache, FetchPolicy, SearchCache, bucket_limit, cached_search_results,
    cached_web_extract, normalize_query, public_ip, search_key,
};
use tempfile::TempDir;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const HTML: &str = "text/html; charset=utf-8";
const PUBLIC_URL: &str = "http://8.8.8.8/page";
const PAGE_BODY: &str = "cached page body";
const SEARCH_PAGE: &str = "<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2F\">Example Domain</a>\
    <a class=\"result__snippet\">This domain is for use in examples</a>";
const SLOW_RESPONSE: Duration = Duration::from_millis(150);
const CONCURRENT_CALLERS: usize = 6;
const TTL: Duration = Duration::from_secs(20 * 60);

fn loopback_or_public(ip: IpAddr) -> bool {
    ip.is_loopback() || public_ip(ip)
}

fn reject_everything(_: IpAddr) -> bool {
    false
}

fn local_policy() -> FetchPolicy {
    FetchPolicy {
        allow_address: loopback_or_public,
        standard_ports_only: false,
        ..FetchPolicy::public()
    }
}

async fn search_server(delay: Duration) -> (MockServer, String) {
    let server = MockServer::start().await;
    Mock::given(path("/html/"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(SEARCH_PAGE, HTML)
                .set_delay(delay),
        )
        .mount(&server)
        .await;
    let endpoint = format!("{}/html/", server.uri());
    (server, endpoint)
}

async fn request_count(server: &MockServer) -> usize {
    server.received_requests().await.map_or(0, |all| all.len())
}

#[test]
fn limits_round_up_to_fixed_buckets() {
    assert_eq!(bucket_limit(1), 10);
    assert_eq!(bucket_limit(10), 10);
    assert_eq!(bucket_limit(11), 20);
    assert_eq!(bucket_limit(21), 50);
    assert_eq!(bucket_limit(51), 100);
    assert_eq!(bucket_limit(500), 100);
}

#[test]
fn keys_ignore_case_spacing_and_limits_in_one_bucket() {
    assert_eq!(normalize_query("  Rust   LANG "), "rust lang");
    assert_eq!(
        search_key("p", "Rust  Lang", 3),
        search_key("p", " rust lang", 9)
    );
    assert_ne!(search_key("p", "rust", 3), search_key("p", "rust", 30));
}

#[tokio::test]
async fn equivalent_searches_share_one_request() {
    let (server, endpoint) = search_server(Duration::ZERO).await;
    let cache = SearchCache::default();
    let policy = local_policy();
    let first = cached_search_results(&cache, &endpoint, "Rust Lang", 3, &policy)
        .await
        .unwrap();
    let second = cached_search_results(&cache, &endpoint, " rust  lang", 7, &policy)
        .await
        .unwrap();
    assert_eq!(first, second);
    assert_eq!(request_count(&server).await, 1);
}

#[tokio::test]
async fn hits_are_trimmed_to_the_requested_limit() {
    let (_server, endpoint) = search_server(Duration::ZERO).await;
    let cache = SearchCache::default();
    let results = cached_search_results(&cache, &endpoint, "rust", 1, &local_policy())
        .await
        .unwrap();
    assert!(results.len() <= 1);
}

#[tokio::test]
async fn concurrent_identical_searches_share_one_flight() {
    let (server, endpoint) = search_server(SLOW_RESPONSE).await;
    let cache = Arc::new(SearchCache::default());
    let policy = Arc::new(local_policy());
    let tasks: Vec<_> = (0..CONCURRENT_CALLERS)
        .map(|_| {
            let (cache, policy, endpoint) = (cache.clone(), policy.clone(), endpoint.clone());
            tokio::spawn(async move {
                cached_search_results(&cache, &endpoint, "rust", 5, &policy).await
            })
        })
        .collect();
    for task in tasks {
        assert!(task.await.unwrap().is_ok());
    }
    assert_eq!(request_count(&server).await, 1);
}

#[tokio::test]
async fn failed_searches_are_not_cached() {
    let cache = SearchCache::default();
    let calls = AtomicUsize::new(0);
    for _ in 0..2 {
        let outcome = cache
            .get_or_fetch("key", || async {
                calls.fetch_add(1, Ordering::SeqCst);
                Err::<Vec<String>, String>("boom".into())
            })
            .await;
        assert!(outcome.is_err());
    }
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test(start_paused = true)]
async fn entries_expire_after_the_ttl() {
    let cache = SearchCache::new(TTL);
    let calls = AtomicUsize::new(0);
    let fetch = || async {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok::<_, String>(vec!["row".to_string()])
    };
    cache.get_or_fetch("key", fetch).await.unwrap();
    tokio::time::advance(TTL - Duration::from_secs(1)).await;
    cache.get_or_fetch("key", fetch).await.unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    tokio::time::advance(Duration::from_secs(2)).await;
    cache.get_or_fetch("key", fetch).await.unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn rejected_urls_never_return_cached_pages() {
    let dir = TempDir::new().unwrap();
    let cache = ExtractCache::new(dir.path().to_path_buf(), TTL);
    cache.put(PUBLIC_URL, PAGE_BODY);
    let open = FetchPolicy {
        allow_address: loopback_or_public,
        ..FetchPolicy::public()
    };
    assert_eq!(
        cached_web_extract(&cache, PUBLIC_URL, &open)
            .await
            .as_deref(),
        Ok(PAGE_BODY)
    );
    let closed = FetchPolicy {
        allow_address: reject_everything,
        ..FetchPolicy::public()
    };
    assert!(
        cached_web_extract(&cache, PUBLIC_URL, &closed)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn rejected_search_endpoints_never_return_cached_results() {
    let (_server, endpoint) = search_server(Duration::ZERO).await;
    let cache = SearchCache::default();
    cached_search_results(&cache, &endpoint, "rust", 5, &local_policy())
        .await
        .unwrap();
    let outcome = cached_search_results(&cache, &endpoint, "rust", 5, &FetchPolicy::public()).await;
    assert!(outcome.is_err());
}
