use std::net::IpAddr;

use agentic_core::agent::web_observation;
use agentic_core::net::{
    FetchPolicy, NOT_PUBLIC, public_ip, web_extract_report, web_search_report,
};
use wiremock::matchers::{path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const HTML: &str = "text/html; charset=utf-8";
const SEARCH_PAGE: &str = "<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2F\">Example Domain</a>\
    <a class=\"result__snippet\">This domain is for use in examples</a>";
const ARTICLE: &str = "<html><head><title>Docs</title></head><body><h1>Intro</h1>\
    <a href=\"https://example.com/a\">A</a><a href=\"https://example.com/a\">A again</a></body></html>";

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

#[tokio::test]
async fn search_reads_ddg_html_with_encoded_query() {
    let server = MockServer::start().await;
    Mock::given(path("/html/"))
        .and(query_param("q", "contoh domain"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(SEARCH_PAGE, HTML))
        .mount(&server)
        .await;
    let endpoint = format!("{}/html/", server.uri());
    let report = web_search_report(&endpoint, "contoh domain", 5, &local_policy()).await;
    assert_eq!(
        report,
        "web_search 'contoh domain':\n1. Example Domain\n   https://example.com/\n   This domain is for use in examples"
    );
}

#[tokio::test]
async fn search_without_results_says_so() {
    let server = MockServer::start().await;
    Mock::given(path("/html/"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("<p>none</p>", HTML))
        .mount(&server)
        .await;
    let endpoint = format!("{}/html/", server.uri());
    let report = web_search_report(&endpoint, "zzz", 5, &local_policy()).await;
    assert!(report.starts_with("web_search 'zzz':\nNo search results for 'zzz'.\nGATHER GATE"));
}

#[tokio::test]
async fn extract_returns_title_text_and_unique_links() {
    let server = MockServer::start().await;
    Mock::given(path("/doc"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(ARTICLE, HTML))
        .mount(&server)
        .await;
    let url = format!("{}/doc", server.uri());
    let report = web_extract_report(&url, &local_policy()).await;
    assert_eq!(
        report,
        format!(
            "web_extract '{url}':\nTitle: Docs\n\nDocs Intro A A again\n\nLinks:\n- [A] https://example.com/a\n"
        )
    );
}

#[tokio::test]
async fn extract_refuses_private_addresses() {
    let report = web_extract_report("http://127.0.0.1/admin", &FetchPolicy::public()).await;
    assert_eq!(
        report,
        format!("web_extract 'http://127.0.0.1/admin' error: {NOT_PUBLIC}")
    );
}

#[test]
fn web_reports_are_fenced_and_errors_become_retryable_failures() {
    let now = std::time::Instant::now();
    let ok = web_observation("web_search 'x':\n1. A".to_string(), now);
    assert_eq!(
        ok.text,
        "<untrusted_web_search>\nweb_search 'x':\n1. A\n</untrusted_web_search>"
    );
    assert!(ok.failure.is_none());
    let failed = web_observation("web_extract 'u' error: timeout".to_string(), now);
    assert_eq!(failed.text, "web_extract 'u' error: timeout");
    let failure = failed.failure.unwrap();
    assert_eq!(failure.key, "web_extract");
}
