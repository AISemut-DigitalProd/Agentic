use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn render_tools() -> Vec<Value> {
    vec![
        tool(
            "render_html",
            "Save standalone HTML and show it as a clickable inline output card in AISemut (previewed in the right-side Output Pane, no new tab). The preview blocks every remote resource and network request, so inline images as data: URIs or SVG and keep scripts and styles inline. ECharts (echarts.init) and Chart.js (new Chart) are inlined automatically when the page uses them; no other external library loads.",
            json!({
                "name": { "type": "string" },
                "html": { "type": "string" },
                "mode": {
                    "type": "string",
                    "enum": ["replace", "append"],
                    "description": "Use 'replace' (default) to create or update the existing output card with the same name in place; use 'append' to append additional slides/sections into an existing multi-slide deck card without creating a duplicate card."
                }
            }),
            &["name", "html"],
        ),
        tool(
            "render_openui",
            "Render a declarative OpenUI spec (hero, kpi_grid/stats, card, table, tabs, timeline, callout, code, list, grid, and interactive ECharts charts: line_chart, area_chart, bar_chart, scatter_chart, donut_chart, candlestick_chart) as a self-contained offline HTML artifact shown in AISemut's Output Pane. Chart components take title, unit and either labels+values, series/datasets [{name, data}], or data rows ({date, value} objects, {date, open, high, low, close} OHLC objects, or [timestamp, open, high, low, close] arrays). Use only real data from tool output.",
            json!({
                "title": { "type": "string" },
                "subtitle": { "type": "string" },
                "theme": { "type": "string", "enum": ["dark", "light"] },
                "components": { "type": "array", "items": { "type": "object" } }
            }),
            &["title", "components"],
        ),
    ]
}

pub(super) fn export_tools() -> Vec<Value> {
    vec![
        tool(
            "export_pdf",
            "Export the current page as PDF into the artifacts folder.",
            json!({
                "name": { "type": "string" }
            }),
            &["name"],
        ),
        tool(
            "export_image",
            "Export the current viewport as PNG into the artifacts folder.",
            json!({
                "name": { "type": "string" }
            }),
            &["name"],
        ),
    ]
}
