use std::net::IpAddr;

use agentic_core::net::{
    FetchPolicy, MAX_BODY_BYTES, NOT_PUBLIC, TOO_LARGE, fetch_text, public_ip,
};
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

const HTML: &str = "text/html; charset=utf-8";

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

async fn serve(route: &str, response: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path(route))
        .respond_with(response)
        .mount(&server)
        .await;
    server
}

fn redirect_to(location: &str) -> ResponseTemplate {
    ResponseTemplate::new(302).insert_header("location", location)
}

#[tokio::test]
async fn public_policy_rejects_private_targets_before_connecting() {
    let policy = FetchPolicy::public();
    for url in [
        "http://127.0.0.1/",
        "http://169.254.1.2/",
        "http://[::1]/",
        "http://[::ffff:192.168.1.2]/",
        "http://localhost/",
        "http://10.1.2.3/",
    ] {
        assert_eq!(
            fetch_text(url, &policy).await.unwrap_err(),
            NOT_PUBLIC,
            "{url}"
        );
    }
}

#[tokio::test]
async fn public_policy_rejects_odd_ports_credentials_and_schemes() {
    let policy = FetchPolicy::public();
    let port_error = "Research requires a standard port and a URL without credentials";
    for url in ["https://example.org:8443/", "https://user@example.org/"] {
        assert_eq!(
            fetch_text(url, &policy).await.unwrap_err(),
            port_error,
            "{url}"
        );
    }
    let scheme = fetch_text("file:///etc/passwd", &policy).await.unwrap_err();
    assert_eq!(scheme, "Research requires an HTTP or HTTPS URL");
}

#[tokio::test]
async fn redirect_into_private_network_is_rejected() {
    let server = serve("/start", redirect_to("http://10.0.0.1/admin")).await;
    let url = format!("{}/start", server.uri());
    assert_eq!(
        fetch_text(&url, &local_policy()).await.unwrap_err(),
        NOT_PUBLIC
    );
}

#[tokio::test]
async fn follows_redirects_and_returns_text() {
    let server = MockServer::start().await;
    Mock::given(path("/a"))
        .respond_with(redirect_to("/b"))
        .mount(&server)
        .await;
    let page = ResponseTemplate::new(200).set_body_raw("halo", HTML);
    Mock::given(path("/b"))
        .respond_with(page)
        .mount(&server)
        .await;
    let fetched = fetch_text(&format!("{}/a#frag", server.uri()), &local_policy())
        .await
        .unwrap();
    assert_eq!(fetched.body, "halo");
    assert_eq!(fetched.content_type, "text/html");
    assert!(fetched.url.ends_with("/b"));
}

#[tokio::test]
async fn stops_after_five_redirects() {
    let server = serve("/loop", redirect_to("/loop")).await;
    let url = format!("{}/loop", server.uri());
    let error = fetch_text(&url, &local_policy()).await.unwrap_err();
    assert_eq!(error, "Too many research redirects");
    assert_eq!(server.received_requests().await.unwrap().len(), 6);
}

#[tokio::test]
async fn rejects_bodies_over_two_mib() {
    let big = "x".repeat(MAX_BODY_BYTES + 1);
    let server = serve("/big", ResponseTemplate::new(200).set_body_raw(big, HTML)).await;
    let url = format!("{}/big", server.uri());
    assert_eq!(
        fetch_text(&url, &local_policy()).await.unwrap_err(),
        TOO_LARGE
    );
    let exact = "y".repeat(MAX_BODY_BYTES);
    let server = serve("/fit", ResponseTemplate::new(200).set_body_raw(exact, HTML)).await;
    let fetched = fetch_text(&format!("{}/fit", server.uri()), &local_policy()).await;
    assert_eq!(fetched.unwrap().body.len(), MAX_BODY_BYTES);
}

#[tokio::test]
async fn rejects_binary_and_error_statuses() {
    let image = ResponseTemplate::new(200).set_body_raw(vec![1u8, 2], "image/png");
    let server = serve("/img", image).await;
    let error = fetch_text(&format!("{}/img", server.uri()), &local_policy()).await;
    assert_eq!(
        error.unwrap_err(),
        "Research response is not a supported text document"
    );
    let server = serve("/gone", ResponseTemplate::new(404)).await;
    let error = fetch_text(&format!("{}/gone", server.uri()), &local_policy()).await;
    assert_eq!(error.unwrap_err(), "Research returned HTTP 404");
}

#[test]
fn public_ip_table() {
    let ip = |text: &str| public_ip(text.parse().unwrap());
    for reserved in [
        "0.0.0.0",
        "10.0.0.1",
        "100.64.0.1",
        "127.0.0.1",
        "169.254.1.1",
        "172.16.0.1",
        "172.31.255.255",
        "192.0.0.1",
        "192.0.2.1",
        "192.88.99.1",
        "192.168.0.1",
        "198.18.0.1",
        "198.51.100.1",
        "203.0.113.1",
        "224.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "ff00::1",
        "fe80::1",
        "fc00::1",
        "fd00::1",
        "2001:db8::1",
        "::ffff:192.168.1.2",
        "::ffff:127.0.0.1",
    ] {
        assert!(!ip(reserved), "{reserved} must be rejected");
    }
    for public in [
        "1.1.1.1",
        "8.8.8.8",
        "93.184.216.34",
        "2606:4700:4700::1111",
        "::ffff:8.8.8.8",
    ] {
        assert!(ip(public), "{public} must be allowed");
    }
}
