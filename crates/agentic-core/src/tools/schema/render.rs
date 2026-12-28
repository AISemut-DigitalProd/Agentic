use serde_json::{Value, json};

use super::builder::tool;

pub(super) fn render_tools() -> Vec<Value> {
    vec![
        tool(
            "render_html",
            "Save standalone HTML and show it as a clickable inline output card in AISemut (previewed in the right-side Output Pane, no new tab). The preview blocks every remote resource and network request, so inline images as data: URIs or SVG and keep scripts and styles inline.",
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
            "Render a declarative OpenUI spec (hero, kpi_grid/stats, card, table, chart, tabs, timeline, callout, code, list, grid) as a self-contained HTML artifact with zero CDN assets, shown in AISemut's Output Pane.",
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
