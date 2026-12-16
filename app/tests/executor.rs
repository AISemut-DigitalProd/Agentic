use app::agent_host::is_web_url;

#[test]
fn only_http_and_https_are_web_urls() {
    assert!(is_web_url("https://example.com"));
    assert!(is_web_url("HTTP://example.com"));
    assert!(is_web_url("  https://example.com/path "));
}

#[test]
fn navigate_and_open_tab_reject_non_web_schemes() {
    for rejected in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "data:text/html,x",
        "example.com",
        "tauri://localhost/selftest/fixture.html",
    ] {
        assert!(!is_web_url(rejected), "{rejected} must be rejected");
    }
}
