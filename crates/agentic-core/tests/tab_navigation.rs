use agentic_core::tabs::{normalize_browser_input, resolve_search_shortcut};

#[test]
fn keeps_explicit_http_and_https_urls() {
    assert_eq!(
        normalize_browser_input("https://example.com/a?b=1").as_deref(),
        Some("https://example.com/a?b=1")
    );
    assert_eq!(
        normalize_browser_input("http://localhost:3000/app").as_deref(),
        Some("http://localhost:3000/app")
    );
}

#[test]
fn adds_scheme_for_localhost_and_domains() {
    assert_eq!(
        normalize_browser_input("localhost:5173").as_deref(),
        Some("http://localhost:5173")
    );
    assert_eq!(
        normalize_browser_input("127.0.0.1:8080/api").as_deref(),
        Some("http://127.0.0.1:8080/api")
    );
    assert_eq!(
        normalize_browser_input("github.com/openai").as_deref(),
        Some("https://github.com/openai")
    );
}

#[test]
fn resolves_slancar_search_shortcuts() {
    assert_eq!(
        resolve_search_shortcut("@g rust webview").as_deref(),
        Some("https://www.google.com/search?q=rust+webview")
    );
    assert_eq!(
        normalize_browser_input("@cr serde").as_deref(),
        Some("https://crates.io/search?q=serde")
    );
    assert_eq!(
        normalize_browser_input("!yt lofi beats").as_deref(),
        Some("https://www.youtube.com/results?search_query=lofi+beats")
    );
}

#[test]
fn falls_back_to_duckduckgo_search() {
    let out = normalize_browser_input("rust webview bang").unwrap();
    assert!(out.starts_with("https://duckduckgo.com/?q="), "{out}");
    assert!(out.contains("rust+webview+bang"), "{out}");
    assert_eq!(normalize_browser_input("   "), None);
}
