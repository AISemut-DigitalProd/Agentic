use std::net::IpAddr;

use agentic_core::net::{FetchPolicy, WebCaches, cached_web_search_report, public_ip};
use agentic_core::settings::AppPaths;
use agentic_core::vault::{EgressHub, guarded_cached_web_extract};
use tempfile::TempDir;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const HTML: &str = "text/html; charset=utf-8";
const PUBLIC_URL: &str = "http://8.8.8.8/page";
const PAGE_BODY: &str = "cached page body";
const SEARCH_PAGE: &str = "<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2F\">Example Domain</a>\
    <a class=\"result__snippet\">This domain is for use in examples</a>";
const SMALL_LIMIT: usize = 3;
const SAME_BUCKET_LIMIT: usize = 7;
const NEXT_BUCKET_LIMIT: usize = 15;

fn loopback_or_public(ip: IpAddr) -> bool {
    ip.is_loopback() || public_ip(ip)
}

fn local_policy() -> FetchPolicy {
    FetchPolicy {
        allow_address: loopback_or_public,
        standard_ports_only: false,
        ..FetchPolicy::public()
    }
}

async fn search_server() -> (MockServer, String) {
    let server = MockServer::start().await;
    Mock::given(path("/html/"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(SEARCH_PAGE, HTML))
        .mount(&server)
        .await;
    let endpoint = format!("{}/html/", server.uri());
    (server, endpoint)
}

async fn request_count(server: &MockServer) -> usize {
    server.received_requests().await.map_or(0, |all| all.len())
}

fn caches_in(dir: &TempDir) -> WebCaches {
    WebCaches::for_paths(&AppPaths::at(dir.path()))
}

#[tokio::test]
async fn repeated_search_report_is_served_from_cache() {
    let dir = TempDir::new().unwrap();
    let caches = caches_in(&dir);
    let (server, endpoint) = search_server().await;
    let first =
        cached_web_search_report(&caches.search, &endpoint, "rust", 5, &local_policy()).await;
    let second =
        cached_web_search_report(&caches.search, &endpoint, "  RUST ", 5, &local_policy()).await;
    assert!(second.ends_with(first.split_once('\n').unwrap().1));
    assert!(first.starts_with("web_search 'rust':\n1. Example Domain"));
    assert_eq!(request_count(&server).await, 1);
}

#[tokio::test]
async fn limits_in_one_bucket_share_a_fetch_and_the_next_bucket_refetches() {
    let dir = TempDir::new().unwrap();
    let caches = caches_in(&dir);
    let (server, endpoint) = search_server().await;
    for limit in [SMALL_LIMIT, SAME_BUCKET_LIMIT] {
        cached_web_search_report(&caches.search, &endpoint, "rust", limit, &local_policy()).await;
    }
    assert_eq!(request_count(&server).await, 1);
    cached_web_search_report(
        &caches.search,
        &endpoint,
        "rust",
        NEXT_BUCKET_LIMIT,
        &local_policy(),
    )
    .await;
    assert_eq!(request_count(&server).await, 2);
}

#[tokio::test]
async fn blocked_endpoint_is_rejected_before_the_cache_is_consulted() {
    let dir = TempDir::new().unwrap();
    let caches = caches_in(&dir);
    let (_server, endpoint) = search_server().await;
    cached_web_search_report(&caches.search, &endpoint, "rust", 5, &local_policy()).await;
    let report =
        cached_web_search_report(&caches.search, &endpoint, "rust", 5, &FetchPolicy::public())
            .await;
    assert!(report.contains("error"));
}

#[tokio::test]
async fn guarded_extract_reads_the_disk_cache_for_public_urls() {
    let dir = TempDir::new().unwrap();
    let caches = caches_in(&dir);
    caches.extract.put(PUBLIC_URL, PAGE_BODY);
    let hub = EgressHub::for_paths(&AppPaths::at(dir.path()));
    let report = guarded_cached_web_extract(
        &hub.swapper(),
        &caches.extract,
        PUBLIC_URL,
        &FetchPolicy::public(),
    )
    .await;
    assert_eq!(report, format!("web_extract '{PUBLIC_URL}':\n{PAGE_BODY}"));
}

#[tokio::test]
async fn guarded_extract_never_serves_cache_past_the_safety_check() {
    let dir = TempDir::new().unwrap();
    let caches = caches_in(&dir);
    caches.extract.put(PUBLIC_URL, PAGE_BODY);
    let hub = EgressHub::for_paths(&AppPaths::at(dir.path()));
    let closed = FetchPolicy {
        allow_address: |_| false,
        ..FetchPolicy::public()
    };
    let report =
        guarded_cached_web_extract(&hub.swapper(), &caches.extract, PUBLIC_URL, &closed).await;
    assert!(report.contains("error"));
    assert!(!report.contains(PAGE_BODY));
}
