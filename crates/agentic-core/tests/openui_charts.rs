use agentic_core::openui::render_openui_html;
use serde_json::{Value, json};

const OPTION_START: &str = r#"<script type="application/json">"#;

fn render_component(component: Value) -> String {
    render_openui_html(&json!({"components": [component]}))
        .unwrap()
        .1
}

fn chart_option(html: &str) -> Value {
    let start = html.find(OPTION_START).expect("chart option script") + OPTION_START.len();
    let end = start + html[start..].find("</script>").unwrap();
    serde_json::from_str(&html[start..end]).unwrap()
}

fn series_types(option: &Value) -> Vec<String> {
    option["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(|series| series["type"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn renders_bar_line_and_donut_as_echarts_with_a_data_table() {
    for (kind, series_type) in [("bar", "bar"), ("line", "line"), ("donut", "pie")] {
        let html = render_component(json!({
            "type": "chart", "title": kind, "chart_type": kind,
            "labels": ["A", "B"], "values": [30.0, 70.0], "unit": "%"
        }));
        assert!(html.contains("data-oui-echart"), "{kind}: no echarts host");
        assert!(html.contains("echarts.init"), "{kind}: library not inlined");
        assert!(html.contains(&format!(r#"data-kind="{kind}""#)), "{kind}");
        assert!(html.contains("<td>A</td><td>30</td>"), "{kind}: table row");
        assert_eq!(series_types(&chart_option(&html)), vec![series_type]);
    }
}

#[test]
fn pages_without_charts_do_not_ship_the_library() {
    let html = render_component(json!({"type": "hero", "title": "Hi"}));
    assert!(!html.contains("echarts.init"));
}

#[test]
fn parses_llm_chart_schemas_and_component_aliases() {
    let cases = [
        json!({"type": "chart", "data": [{"x": "Mon", "y": 10}, {"x": "Tue", "y": 20}]}),
        json!({"type": "line_chart", "data": [{"date": "2026-12-01", "price": 47000.5}]}),
        json!({"type": "chart", "series": [{"name": "USD", "data": [3, 4, 5]}]}),
        json!({"type": "chart", "points": [["A", "12"], ["B", "13.5"]]}),
        json!({"type": "bar_chart", "labels": ["Revenue"], "values": ["$47,903.50"]}),
        json!({"type": "pie_chart", "chartType": "pie", "data": [{"name": "A", "value": 3}]}),
        json!({"type": "chart", "variant": "area", "labels": ["A", "B"], "values": [1, 2]}),
    ];
    for component in cases {
        let html = render_component(component.clone());
        assert!(html.contains("data-oui-echart"), "{component}");
        assert!(!html.contains("No chart data."), "{component}");
    }
    let strings =
        render_component(json!({"type": "chart", "labels": ["A"], "values": ["$47,903.50"]}));
    assert_eq!(
        chart_option(&strings)["series"][0]["data"],
        json!([47903.5])
    );
    let nested = render_component(json!({"type": "line_chart", "unit": "USD", "data": {
        "labels": ["2026-12-01", "2026-12-02"],
        "series": [{"name": "Close", "color": "#f97316", "data": [59747, 51341]}]
    }}));
    assert_eq!(
        chart_option(&nested)["series"][0]["data"],
        json!([59747.0, 51341.0])
    );
    let chartjs = render_component(json!({"type": "bar_chart", "data": {
        "labels": ["A", "B"], "datasets": [{"label": "Sales", "data": [1, 2]}]
    }}));
    assert!(chartjs.contains("<th>Sales</th>"));
    let series = render_component(
        json!({"type": "chart", "series": [{"name": "USD", "values": ["47903"]}]}),
    );
    assert!(
        series.contains(r#"data-unit="USD""#),
        "series name becomes the unit"
    );
}

#[test]
fn renders_candlesticks_from_ohlc_objects_and_arrays() {
    let objects = render_component(json!({"type": "chart", "data": [
        {"date": "2026-12-01", "open": 10, "high": 14, "low": 9, "close": 12},
        {"date": "2026-12-02", "Open": 12, "High": 13, "Low": 8, "Close": 9}
    ]}));
    let option = chart_option(&objects);
    assert_eq!(series_types(&option), vec!["candlestick"]);
    assert_eq!(
        option["series"][0]["data"][0],
        json!([10.0, 12.0, 9.0, 14.0])
    );
    assert!(objects.contains("<th>Open</th><th>High</th><th>Low</th><th>Close</th>"));
    let arrays = render_component(json!({"type": "candlestick_chart", "data": [
        [1_767_225_600_000_i64, 100, 110, 95, 105],
        [1_767_312_000_000_i64, 105, 108, 99, 101]
    ]}));
    let option = chart_option(&arrays);
    assert_eq!(series_types(&option), vec!["candlestick"]);
    assert_eq!(option["xAxis"]["data"][0], json!("2026-01-01"));
}

#[test]
fn renders_multiple_series_with_a_legend() {
    let html = render_component(json!({"type": "line_chart", "labels": ["Q1", "Q2"],
        "datasets": [{"label": "North", "data": [1, 2]}, {"label": "South", "data": [3, 4]}]}));
    let option = chart_option(&html);
    assert_eq!(series_types(&option), vec!["line", "line"]);
    assert_eq!(option["legend"]["show"], json!(true));
    assert!(html.contains("<th>North</th><th>South</th>"));
    let wide = render_component(json!({"type": "bar_chart", "data": [
        {"month": "Jan", "sales": 5, "costs": 3}, {"month": "Feb", "sales": 6, "costs": 4}
    ]}));
    assert_eq!(chart_option(&wide)["series"].as_array().unwrap().len(), 2);
}

#[test]
fn empty_and_non_positive_charts_report_clearly() {
    let empty = render_component(json!({"type": "chart", "title": "Nothing"}));
    assert!(empty.contains("No chart data."));
    let donut = render_component(json!({"type": "donut", "labels": ["A"], "values": [0]}));
    assert!(donut.contains("No positive values to chart."));
}

#[test]
fn react_style_props_feed_the_component() {
    let html = render_component(json!({"type": "card",
        "props": {"title": "Harga Bitcoin", "subtitle": "CoinGecko"},
        "children": [{"type": "line_chart",
            "props": {"title": "BTC", "unit": "$", "labels": ["2 Des", "3 Des"], "values": [60139, 59655]}}]}));
    assert!(!html.contains("No chart data."));
    assert!(html.contains("Harga Bitcoin"));
    assert_eq!(chart_option(&html)["series"][0]["data"][1], json!(59655.0));
}
