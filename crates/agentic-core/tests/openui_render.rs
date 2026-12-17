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
        "oui-svg",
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

#[test]
fn renders_bar_line_and_donut_charts_as_inline_svg() {
    for kind in ["bar", "line", "donut"] {
        let spec = json!({
            "title": kind,
            "components": [{
                "type": "chart",
                "title": kind,
                "chart_type": kind,
                "labels": ["A", "B"],
                "values": [30.0, 70.0],
                "unit": "%"
            }]
        });
        let (_, html) = render_openui_html(&spec).unwrap();
        assert!(html.contains("<svg"), "{kind}: no inline svg");
        assert!(html.contains("A: 30 %"), "{kind}: hover value missing");
        match kind {
            "bar" => assert!(html.contains("<rect"), "bar chart missing rects"),
            "line" => assert!(html.contains("<polyline"), "line chart missing polyline"),
            _ => assert!(
                html.contains("stroke-dasharray"),
                "donut chart missing arcs"
            ),
        }
    }
}

#[test]
fn parses_llm_chart_schemas_and_component_aliases() {
    let cases = [
        json!({"type": "chart", "title": "XY",
               "data": [{"x": "Mon", "y": 10}, {"x": "Tue", "y": 20}]}),
        json!({"type": "line_chart", "title": "Price",
               "data": [{"date": "2026-12-01", "price": 47000.5},
                        {"date": "2026-12-02", "price": 47903.5}]}),
        json!({"type": "chart", "title": "Series",
               "series": [{"name": "USD", "data": [3, 4, 5]}]}),
        json!({"type": "chart", "title": "Pairs",
               "points": [["A", "12"], ["B", "13.5"]]}),
        json!({"type": "bar_chart", "title": "Strings",
               "labels": ["Revenue"], "values": ["$47,903.50"]}),
        json!({"type": "pie_chart", "title": "Slices",
               "chartType": "pie", "data": [{"name": "A", "value": 3}]}),
        json!({"type": "chart", "title": "Alias",
               "variant": "area", "labels": ["A", "B"], "values": [1, 2]}),
    ];
    for component in cases {
        let title = component["title"].as_str().unwrap().to_string();
        let spec = json!({"components": [component.clone()]});
        let (_, html) = render_openui_html(&spec).unwrap();
        assert!(html.contains("<svg"), "{title}: chart must render an SVG");
        assert!(
            !html.contains("No chart data."),
            "{title}: chart data was not parsed"
        );
    }
    let (_, line) = render_openui_html(&json!({
        "components": [{"type": "line_chart",
            "data": [{"date": "01", "price": 1}, {"date": "02", "price": 2}]}]
    }))
    .unwrap();
    assert!(
        line.contains("<polyline"),
        "line_chart alias must default to line"
    );
    assert!(line.contains("01: 1"), "date label must reach the tooltip");
    let (_, donut) = render_openui_html(&json!({
        "components": [{"type": "pie_chart", "chart_type": "pie",
            "labels": ["A", "B"], "values": [1, 3]}]
    }))
    .unwrap();
    assert!(
        donut.contains("stroke-dasharray"),
        "pie alias must render donut arcs"
    );
    let (_, strings) = render_openui_html(&json!({
        "components": [{"type": "chart", "labels": ["A"], "values": ["$47,903.50"]}]
    }))
    .unwrap();
    assert!(strings.contains("47903.5"), "currency strings must parse");
    let (_, series) = render_openui_html(&json!({
        "components": [{"type": "chart", "series": [{"name": "USD", "values": ["47903"]}]}]
    }))
    .unwrap();
    assert!(series.contains("47903"), "series values must parse");
    assert!(series.contains("USD"), "series name becomes the unit");
}
