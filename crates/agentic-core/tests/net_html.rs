use agentic_core::net::{
    compact_json_body, extract_title_and_links, html_to_text, parse_ddg_results, unwrap_ddg_url,
};
use serde_json::{Value, json};

#[test]
fn html_to_text_strips_scripts_styles_and_tags() {
    let html = "<html><head><style>body{color:red}</style><script>alert(1)</script></head>\
        <body><h1>Halo</h1><p>Dunia &amp; AI</p></body></html>";
    let text = html_to_text(html, 500);
    assert_eq!(text, "Halo Dunia & AI");
}

#[test]
fn html_to_text_handles_multibyte_inside_script_and_limit() {
    let html = format!("<script>°°°</script><p>{}</p>", "a".repeat(9230));
    let text = html_to_text(&html, 64);
    assert!(text.starts_with('a'), "{text}");
    assert!(text.ends_with('…'), "{text}");
    assert!(text.chars().count() <= 66, "{text}");
    assert!(html_to_text("<p>°Halo°</p>", 500).contains("°Halo°"));
}

#[test]
fn ddg_redirects_unwrap_to_their_target() {
    assert_eq!(
        unwrap_ddg_url("//duckduckgo.com/l/?uddg=https%3A%2F%2Fexample.com%2Fpage%3Fa%3D1&rut=abc"),
        "https://example.com/page?a=1"
    );
    assert_eq!(
        unwrap_ddg_url("https://duckduckgo.com/l/?uddg=https%3A%2F%2Frust-lang.org%2F"),
        "https://rust-lang.org/"
    );
    assert_eq!(
        unwrap_ddg_url("https://example.com/x"),
        "https://example.com/x"
    );
    assert_eq!(
        unwrap_ddg_url("https://duckduckgo.com/l/?uddg=javascript%3Aalert(1)"),
        "https://duckduckgo.com/l/?uddg=javascript%3Aalert(1)"
    );
    assert_eq!(unwrap_ddg_url(""), "");
}

#[test]
fn title_and_links_are_read_once_each() {
    let html = "<html><head><title> Halo &amp; Dunia </title></head><body>\
        <p>Isi artikel.</p>\
        <a href=\"https://a.dev/1\">Satu</a>\
        <a href=\"https://a.dev/1\">Duplikat</a>\
        <a href=\"mailto:x@y.z\">Mail</a>\
        <a href=\"https://b.dev/2\"></a></body></html>";
    let page = extract_title_and_links(html, 500, 12);
    assert_eq!(page.title.as_deref(), Some("Halo & Dunia"));
    assert!(page.text.contains("Isi artikel."));
    assert_eq!(
        page.links,
        vec![
            ("Satu".to_string(), "https://a.dev/1".to_string()),
            ("https://b.dev/2".to_string(), "https://b.dev/2".to_string()),
        ]
    );
}

#[test]
fn json_bodies_stay_valid_json() {
    let body = r#"{"bitcoin":{"usd":47903.5,"id":"bitcoin"},"prices":[[1765000000000,47903.5]]}"#;
    let out = compact_json_body(body, 8_000).unwrap();
    let parsed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(parsed["bitcoin"]["usd"], json!(47903.5));
    assert_eq!(parsed["prices"][0][1], json!(47903.5));
    assert!(compact_json_body("<html>{\"a\":1}</html>", 8_000).is_none());
    assert!(compact_json_body("plain text", 8_000).is_none());
    let cut = compact_json_body(body, 20).unwrap();
    assert_eq!(cut.chars().count(), 21);
}

#[test]
fn ddg_results_are_numbered_with_real_targets() {
    let html = "<a class=\"result__a\" href=\"//duckduckgo.com/l/?uddg=https%3A%2F%2Frust-lang.org%2F\">Rust <b>Lang</b></a>\
        <a class=\"result__snippet\" href=\"x\">A language empowering everyone</a>\
        <a class=\"result__a\" href=\"https://doc.rust-lang.org/book/\">The Book</a>\
        <a class=\"result__snippet\">Learn Rust</a>";
    let results = parse_ddg_results(html, 5);
    assert_eq!(
        results,
        vec![
            "1. Rust Lang\n   https://rust-lang.org/\n   A language empowering everyone",
            "2. The Book\n   https://doc.rust-lang.org/book/\n   Learn Rust",
        ]
    );
    assert_eq!(parse_ddg_results(html, 1).len(), 1);
}

#[test]
fn long_price_series_fit_whole_with_a_sampling_note() {
    let prices: Vec<Value> = (0..721_u64)
        .map(|hour| json!([1_765_000_000_000_u64 + hour * 3_600_000, 87_234.123_456_789]))
        .collect();
    let body =
        json!({ "prices": prices.clone(), "market_caps": prices.clone(), "total_volumes": prices })
            .to_string();
    let out = compact_json_body(&body, 16_000).unwrap();
    let (note, json_text) = out.split_once('\n').unwrap();
    assert!(note.contains("$.prices 721 -> 90 points"));
    let parsed: Value = serde_json::from_str(json_text).unwrap();
    assert_eq!(
        parsed["prices"][89][0],
        json!(1_765_000_000_000_u64 + 720 * 3_600_000)
    );
}
