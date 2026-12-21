use app::artifacts::{ARTIFACT_CSP, artifact_name};

#[test]
fn only_flat_html_artifact_names_are_served() {
    assert_eq!(artifact_name("sales-deck.html"), Some("sales-deck.html"));
    assert_eq!(
        artifact_name("openui-q4_report.html"),
        Some("openui-q4_report.html")
    );
    for bad in [
        "../secret.html",
        "a/b.html",
        "deck.js",
        ".html",
        "x y.html",
        "%2e%2e.html",
    ] {
        assert_eq!(artifact_name(bad), None, "{bad}");
    }
}

#[test]
fn artifact_csp_blocks_network_and_external_scripts() {
    for directive in [
        "default-src 'none'",
        "script-src 'unsafe-inline';",
        "connect-src 'none'",
    ] {
        assert!(ARTIFACT_CSP.contains(directive), "{directive}");
    }
}
