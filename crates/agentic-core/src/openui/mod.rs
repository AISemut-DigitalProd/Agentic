mod blocks;
mod chart;
mod chart_check;
mod chart_data;
mod chart_option;
mod chart_rows;
mod chart_spec;
mod chart_table;
mod dispatch;
mod epoch;
mod kpis;
mod sections;
mod table;
mod text;
mod text_blocks;

use serde_json::Value;

use crate::output::ECHARTS_JS;

use chart::CHART_MARKER;
use chart_check::chart_label_mismatch;
use dispatch::render_components;
pub(crate) use text::esc;
use text::text_field;

const CSS: &str = include_str!("../../assets/openui/openui.css");
const JS: &str = include_str!("../../assets/openui/openui.js");
const CHARTS_JS: &str = include_str!("../../assets/openui/openui_charts.js");
const MAX_COMPONENTS: usize = 240;
const DEFAULT_TITLE: &str = "OpenUI";

struct PageTitle {
    text: String,
    show_header: bool,
}

fn spec_components(obj: &serde_json::Map<String, Value>) -> Result<Vec<Value>, String> {
    match obj.get("components") {
        Some(Value::Array(items)) if items.is_empty() => Err(
            "OpenUI `components` is empty. Add at least one component, e.g. {\"type\": \"hero\", \"title\": \"Hi\"}."
                .into(),
        ),
        Some(Value::Array(items)) => Ok(items.clone()),
        Some(_) => Err("OpenUI `components` must be an array of component objects.".into()),
        None if obj.contains_key("type") => Ok(vec![Value::Object(obj.clone())]),
        None => Err(
            "OpenUI spec is missing `components`. Add at least one component, e.g. {\"type\": \"hero\", \"title\": \"Hi\"}."
                .into(),
        ),
    }
}

fn page_title(obj: &serde_json::Map<String, Value>, components: &[Value]) -> PageTitle {
    let explicit = text_field(obj.get("title"));
    if !explicit.is_empty() && !obj.contains_key("type") {
        return PageTitle {
            text: explicit,
            show_header: true,
        };
    }
    let first_component_title = components
        .iter()
        .map(|component| text_field(component.get("title")))
        .find(|title| !title.is_empty());
    match first_component_title {
        Some(text) => PageTitle {
            text,
            show_header: false,
        },
        None => PageTitle {
            text: DEFAULT_TITLE.to_string(),
            show_header: true,
        },
    }
}

pub fn render_openui_html(spec: &Value) -> Result<(String, String), String> {
    let Some(obj) = spec.as_object() else {
        return Err(
            "OpenUI spec must be a JSON object with a `components` array, e.g. {\"title\": \"Report\", \"components\": [{\"type\": \"hero\", \"title\": \"Hi\"}]}."
                .into(),
        );
    };
    let components = spec_components(obj)?;
    if let Some(error) = chart_label_mismatch(&Value::Array(components.clone())) {
        return Err(error);
    }
    let title = page_title(obj, &components);
    let subtitle = text_field(obj.get("subtitle"));
    let theme = if obj.get("theme").and_then(Value::as_str) == Some("light") {
        "light"
    } else {
        "dark"
    };
    let mut counter = 0usize;
    let capped = &components[..components.len().min(MAX_COMPONENTS)];
    let body = render_components(capped, 0, &mut counter);
    let html = document(&title, &subtitle, theme, &body);
    Ok((title.text, html))
}

fn header(title: &PageTitle, subtitle: &str) -> String {
    if !title.show_header {
        return String::new();
    }
    if subtitle.is_empty() {
        return format!(
            r#"<header class="oui-head"><h1>{}</h1></header>"#,
            esc(&title.text)
        );
    }
    format!(
        r#"<header class="oui-head"><h1>{}</h1><p>{}</p></header>"#,
        esc(&title.text),
        esc(subtitle)
    )
}

fn chart_scripts(body: &str) -> String {
    if !body.contains(CHART_MARKER) {
        return String::new();
    }
    format!("<script>{ECHARTS_JS}</script>\n<script>{CHARTS_JS}</script>")
}

fn document(title: &PageTitle, subtitle: &str, theme: &str, body: &str) -> String {
    let head = header(title, subtitle);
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
        title_html = esc(&title.text),
        CSS = CSS,
        JS = JS,
        charts = chart_scripts(body)
    )
}
