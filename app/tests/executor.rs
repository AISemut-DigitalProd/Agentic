use app::agent_host::{is_web_url, minimal_tools};

#[test]
fn only_http_and_https_are_web_urls() {
    assert!(is_web_url("https://example.com"));
    assert!(is_web_url("HTTP://example.com"));
    assert!(!is_web_url("javascript:alert(1)"));
    assert!(!is_web_url("file:///etc/passwd"));
    assert!(!is_web_url("example.com"));
}

#[test]
fn minimal_tools_expose_navigate_and_done() {
    let names: Vec<String> = minimal_tools()
        .iter()
        .map(|tool| tool["function"]["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(names, ["navigate", "done"]);
}
