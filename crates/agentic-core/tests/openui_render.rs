use agentic_core::openui::render_openui_html;
use serde_json::{Value, json};

fn sample_spec() -> Value {
    json!({
        "title": "Quarterly Review",
        "subtitle": "Snapshot of the latest numbers",
        "theme": "dark",
        "components": [
            {"type": "hero", "title": "Revenue", "subtitle": "Q3", "badge": "Live"},
            {"type": "kpi_grid", "items": [
                {"label": "MRR", "value": "$12k", "delta": "+8%", "trend": "up"},
                {"label": "Churn", "value": "2.1%", "delta": "-0.4%", "trend": "down"}
            ]},
            {"type": "stats", "items": [{"label": "Users", "value": "1,204", "trend": "neutral"}]},
            {"type": "card", "title": "Notes", "subtitle": "Sub", "badge": "New", "body": "line one\nline two",
             "children": [{"type": "list", "items": ["a", "b"]}]},
            {"type": "table", "title": "Deals", "columns": ["Name", "Amount"],
             "rows": [["Acme", 1200], ["Globex", 900]], "searchable": true},
            {"type": "chart", "title": "Bars", "chart_type": "bar",
             "labels": ["Mon", "Tue"], "values": [3.0, 7.5], "unit": "k"},
            {"type": "chart", "title": "Line", "chart_type": "line",
             "labels": ["Mon", "Tue"], "values": [1.0, 5.0], "unit": "ms"},
            {"type": "chart", "title": "Donut", "chart_type": "donut",
             "labels": ["A", "B"], "values": [60.0, 40.0], "unit": "%"},
            {"type": "tabs", "items": [
                {"label": "One", "content": "first",
                 "children": [{"type": "callout", "tone": "success", "title": "OK", "body": "good"}]},
                {"label": "Two", "content": "second"}
            ]},
            {"type": "timeline", "title": "History", "items": [
                {"time": "09:00", "title": "Start", "detail": "Began", "status": "done"}
            ]},
            {"type": "callout", "tone": "warn", "title": "Heads up", "body": "Careful"},
            {"type": "code", "language": "rust", "code": "fn main() { println!(\"hi\"); }", "caption": "main.rs"},
            {"type": "list", "title": "Items", "items": ["x", "y"]},
            {"type": "grid", "columns": 3, "children": [
                {"type": "list", "items": ["g1"]},
                {"type": "list", "items": ["g2"]}
            ]}
        ]
    })
}

#[test]
fn renders_every_component_into_one_document() {
    let (title, html) = render_openui_html(&sample_spec()).unwrap();
    assert_eq!(title, "Quarterly Review");
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.trim_end().ends_with("</html>"));
    assert!(html.contains(r#"data-theme="dark""#));
    assert!(html.contains("Content-Security-Policy"));
    assert!(html.contains("prefers-reduced-motion"));
    for marker in [
        "oui-hero",
        "oui-kpi-value",
        "oui-kpi-label",
        "oui-table",
        "oui-search",
        "oui-echart",
        "oui-chart-data",
        "oui-tabs",
        "oui-tabbar",
        "oui-panel",
        "oui-timeline",
        "oui-callout warn",
        "oui-code",
        "oui-list",
        "oui-grid3",
        "oui-stack",
    ] {
        assert!(html.contains(marker), "missing {marker}");
    }
    assert!(
        html.contains("&quot;hi&quot;"),
        "code block must be escaped"
    );
    assert!(html.contains("Quarterly Review"));
    assert!(html.contains("Snapshot of the latest numbers"));
}
