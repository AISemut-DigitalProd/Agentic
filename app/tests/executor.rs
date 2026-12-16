use app::agent_host::is_web_url;

#[test]
fn only_http_and_https_are_web_urls() {
    assert!(is_web_url("https://example.com"));
    assert!(is_web_url("HTTP://example.com"));
    assert!(!is_web_url("javascript:alert(1)"));
    assert!(!is_web_url("file:///etc/passwd"));
    assert!(!is_web_url("example.com"));
}
