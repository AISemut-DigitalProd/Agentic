use std::net::IpAddr;

use agentic_core::net::{
    FetchPolicy, SearchProvider, parse_bing_rss_results, parse_ddg_results,
    parse_wikipedia_results, public_ip, search_through,
};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const BING_FIXTURE: &str = include_str!("fixtures/bing_rss_sample.xml");
const WIKIPEDIA_FIXTURE: &str = include_str!("fixtures/wikipedia_search_sample.json");
const BLOCK_PAGE: &str = "<html><title>Verification</title></html>";
const DDG_PAGE: &str = "<a class=\"result__a\" href=\"https://example.com/\">Example</a>\
    <a class=\"result__snippet\">An example</a>";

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

async fn serve(server: &MockServer, route: &str, status: u16, body: &'static str) {
    Mock::given(path(route))
        .respond_with(ResponseTemplate::new(status).set_body_raw(body, "text/html"))
        .mount(server)
        .await;
}

fn provider(
    server: &MockServer,
    route: &str,
    parse: fn(&str, usize) -> Vec<String>,
) -> SearchProvider {
    SearchProvider {
        url_prefix: format!("{}{route}?q=", server.uri()),
        parse,
    }
}

#[test]
fn bing_rss_items_are_decoded_and_unsafe_links_dropped() {
    assert_eq!(
        parse_bing_rss_results(BING_FIXTURE, 5),
        vec![
            "1. Rust Programming Language\n   https://rust-lang.org/\n   Rust is blazingly fast & memory-efficient.",
            "2. Install Rust &#183; Rust\n   https://rust-lang.org/tools/install/\n   All tools are installed to ~/.cargo/bin.",
        ]
    );
    assert_eq!(parse_bing_rss_results(BING_FIXTURE, 1).len(), 1);
    assert!(parse_bing_rss_results("<html></html>", 5).is_empty());
}

#[test]
fn wikipedia_hits_become_article_links() {
    let results = parse_wikipedia_results(WIKIPEDIA_FIXTURE, 5);
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0],
        "1. Rust (programming language)\n   https://en.wikipedia.org/wiki/Rust_%28programming_language%29\n   Rust is a general-purpose language"
    );
    assert!(parse_wikipedia_results("not json", 5).is_empty());
}

#[tokio::test]
async fn chain_skips_block_pages_and_errors() {
    let server = MockServer::start().await;
    serve(&server, "/blocked", 200, BLOCK_PAGE).await;
    serve(&server, "/broken", 500, "").await;
    serve(&server, "/bing", 200, BING_FIXTURE).await;
    let providers = [
        provider(&server, "/blocked", parse_ddg_results),
        provider(&server, "/broken", parse_ddg_results),
        provider(&server, "/bing", parse_bing_rss_results),
    ];
    let results = search_through(&providers, "rust", 5, &local_policy())
        .await
        .unwrap();
    assert_eq!(results.len(), 2);
    assert!(results[0].contains("rust-lang.org"));
}

#[tokio::test]
async fn chain_stops_at_the_first_provider_with_results() {
    let server = MockServer::start().await;
    serve(&server, "/ddg", 200, DDG_PAGE).await;
    let providers = [
        provider(&server, "/ddg", parse_ddg_results),
        provider(&server, "/never-mounted", parse_bing_rss_results),
    ];
    let results = search_through(&providers, "rust", 5, &local_policy())
        .await
        .unwrap();
    assert_eq!(
        results,
        vec!["1. Example\n   https://example.com/\n   An example"]
    );
}

#[tokio::test]
async fn chain_is_empty_when_every_provider_is_blocked_and_errors_when_all_fail() {
    let server = MockServer::start().await;
    serve(&server, "/blocked", 200, BLOCK_PAGE).await;
    serve(&server, "/broken", 500, "").await;
    let blocked = [provider(&server, "/blocked", parse_ddg_results)];
    assert!(
        search_through(&blocked, "rust", 5, &local_policy())
            .await
            .unwrap()
            .is_empty()
    );
    let mixed = [
        provider(&server, "/broken", parse_ddg_results),
        provider(&server, "/blocked", parse_ddg_results),
    ];
    assert!(
        search_through(&mixed, "rust", 5, &local_policy())
            .await
            .unwrap()
            .is_empty()
    );
    let broken = [provider(&server, "/broken", parse_ddg_results)];
    assert!(
        search_through(&broken, "rust", 5, &local_policy())
            .await
            .is_err()
    );
}
