mod blocks;
mod chart;
mod chart_data;
mod chart_option;
mod chart_rows;
mod chart_spec;
mod chart_table;
mod dispatch;
mod epoch;
mod sections;
mod table;
mod text;
mod text_blocks;

use serde_json::Value;

use crate::output::ECHARTS_JS;

use chart::CHART_MARKER;
use dispatch::render_components;
pub(crate) use text::esc;
use text::text_field;

const CSS: &str = include_str!("../../assets/openui/openui.css");
const JS: &str = include_str!("../../assets/openui/openui.js");
const CHARTS_JS: &str = include_str!("../../assets/openui/openui_charts.js");
const MAX_COMPONENTS: usize = 240;

pub fn render_openui_html(spec: &Value) -> Result<(String, String), String> {
    let Some(obj) = spec.as_object() else {
        return Err(
            "OpenUI spec must be a JSON object with a `components` array, e.g. {\"title\": \"Report\", \"components\": [{\"type\": \"hero\", \"title\": \"Hi\"}]}."
                .into(),
        );
    };
    let components = match obj.get("components") {
        Some(Value::Array(items)) => items,
        Some(_) => return Err("OpenUI `components` must be an array of component objects.".into()),
        None => {
            return Err(
                "OpenUI spec is missing `components`. Add at least one component, e.g. {\"type\": \"hero\", \"title\": \"Hi\"}."
                    .into(),
            );
        }
    };
    if components.is_empty() {
        return Err(
            "OpenUI `components` is empty. Add at least one component, e.g. {\"type\": \"hero\", \"title\": \"Hi\"}."
                .into(),
        );
    }
    let title = {
        let raw = text_field(obj.get("title"));
        if raw.is_empty() {
            "OpenUI".to_string()
        } else {
            raw
        }
    };
    let subtitle = text_field(obj.get("subtitle"));
    let theme = if obj.get("theme").and_then(Value::as_str) == Some("light") {
        "light"
    } else {
        "dark"
    };
    let mut counter = 0usize;
    let capped = &components[..components.len().min(MAX_COMPONENTS)];
    let body = render_components(capped, 0, &mut counter);
    Ok((title.clone(), document(&title, &subtitle, theme, &body)))
}

fn chart_scripts(body: &str) -> String {
    if !body.contains(CHART_MARKER) {
        return String::new();
    }
    format!("<script>{ECHARTS_JS}</script>\n<script>{CHARTS_JS}</script>")
}

fn document(title: &str, subtitle: &str, theme: &str, body: &str) -> String {
    let head = if subtitle.is_empty() {
        format!(
            r#"<header class="oui-head"><h1>{}</h1></header>"#,
            esc(title)
        )
    } else {
        format!(
            r#"<header class="oui-head"><h1>{}</h1><p>{}</p></header>"#,
            esc(title),
            esc(subtitle)
        )
    };
    format!(
        r#"<!doctype html>
<html lang="en" data-theme="{theme}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:; font-src data:; base-uri 'none'; form-action 'none'; object-src 'none'; frame-ancestors 'none'">
<title>{title_html}</title>
<style>{CSS}</style>
</head>
<body>
<div class="oui-wrap">
{head}
<main class="oui-main">{body}</main>
</div>
<script>{JS}</script>
{charts}
</body>
</html>
"#,
        theme = theme,
        title_html = esc(title),
        CSS = CSS,
        JS = JS,
        charts = chart_scripts(body)
    )
}
