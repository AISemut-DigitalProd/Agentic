use agentic_core::openui::render_openui_html;
use serde_json::json;

#[test]
fn escapes_xss_payloads_in_every_field() {
    let spec = json!({
        "title": "<script>alert(1)</script>",
        "subtitle": "\" onload=\"alert(2)",
        "components": [
            {"type": "hero", "title": "<script>alert(3)</script>",
             "subtitle": "\" onload=\"alert(4)", "badge": "<b>x</b>"},
            {"type": "card", "title": "\" onload=\"alert(5)",
             "body": "<script>alert(6)</script>",
             "children": [{"type": "list", "items": ["<script>alert(7)</script>"]}]},
            {"type": "table", "columns": ["<script>alert(8)</script>"],
             "rows": [["<img src=x onerror=alert(9)>"], ["\" onload=\"alert(10)"]]},
            {"type": "chart", "chart_type": "bar", "labels": ["<script>alert(11)</script>"],
             "values": [1.0], "unit": "<script>alert(12)</script>"},
            {"type": "callout", "tone": "info", "title": "<script>alert(13)</script>",
             "body": "<script>alert(14)</script>"},
            {"type": "code", "language": "html", "code": "<script>alert(15)</script>",
             "caption": "<script>alert(16)</script>"},
            {"type": "timeline", "items": [{
                "time": "<script>alert(17)</script>",
                "title": "<script>alert(18)</script>",
                "detail": "<script>alert(19)</script>",
                "status": "<script>alert(20)</script>"
            }]}
        ]
    });
    let (title, html) = render_openui_html(&spec).unwrap();
    assert_eq!(title, "<script>alert(1)</script>");
    for i in 1..=20 {
        assert!(
            !html.contains(&format!("<script>alert({i})</script>")),
            "raw script payload {i} leaked into HTML"
        );
    }
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(html.contains("&quot; onload=&quot;alert(2)"));
    assert!(!html.contains("onload=\"alert(2)"));
    assert!(!html.contains("<img src=x onerror=alert(9)>"));
    assert!(html.contains("&lt;img src=x onerror=alert(9)&gt;"));
}

#[test]
fn rejects_missing_or_empty_components() {
    assert!(
        render_openui_html(&json!({}))
            .unwrap_err()
            .contains("components")
    );
    assert!(
        render_openui_html(&json!({"components": []}))
            .unwrap_err()
            .contains("at least one")
    );
    assert!(
        render_openui_html(&json!({"components": "hero"}))
            .unwrap_err()
            .contains("array")
    );
    assert!(render_openui_html(&json!("text")).is_err());
    assert!(render_openui_html(&json!({"components": [{"type": "hero"}]})).is_ok());
}

#[test]
fn untitled_spec_takes_the_first_component_title_without_a_duplicate_heading() {
    let chart = json!({"type": "line_chart", "title": "Penjualan 2026",
        "data": [{"bulan": "Jan", "kopi": 5}]});
    let (title, html) = render_openui_html(&json!({"components": [chart]})).unwrap();
    assert_eq!(title, "Penjualan 2026");
    assert!(html.contains("<title>Penjualan 2026</title>"));
    assert!(!html.contains("<header"));
    let (lone_title, lone_html) = render_openui_html(&chart).unwrap();
    assert_eq!(lone_title, "Penjualan 2026");
    assert!(lone_html.contains("data-oui-echart"));
}

#[test]
fn supports_light_theme_and_default_title() {
    let (title, html) =
        render_openui_html(&json!({"theme": "light", "components": [{"type": "hero"}]})).unwrap();
    assert_eq!(title, "OpenUI");
    assert!(html.contains(r#"data-theme="light""#));
    assert!(html.contains("<h1>OpenUI</h1>"));
    let (_, dark) = render_openui_html(&json!({"components": [{"type": "hero"}]})).unwrap();
    assert!(dark.contains(r#"data-theme="dark""#));
}

#[test]
fn chart_data_parsing_escapes_untrusted_labels() {
    let (_, html) = render_openui_html(&json!({
        "components": [{"type": "line_chart", "title": "<img src=x onerror=alert(1)>",
            "data": [{"date": "<script>alert(2)</script>", "price": 5}]}]
    }))
    .unwrap();
    assert!(html.contains("data-oui-echart"));
    assert!(!html.contains("<script>alert(2)</script>"));
    assert!(!html.contains("<img src=x onerror=alert(1)>"));
    assert!(html.contains("&lt;script&gt;alert(2)&lt;/script&gt;"));
}

#[test]
fn unknown_component_types_are_reported_safely() {
    let (_, html) = render_openui_html(&json!({
        "components": [{"type": "<script>alert(99)</script>"}]
    }))
    .unwrap();
    assert!(html.contains("Unsupported OpenUI component type"));
    assert!(!html.contains("<script>alert(99)</script>"));
}
