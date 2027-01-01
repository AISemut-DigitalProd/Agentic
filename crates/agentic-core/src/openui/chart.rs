use serde_json::{Map, Value};

use super::chart_data::DONUT;
use super::chart_option::{chart_option, donut_has_data};
use super::chart_spec::chart_spec;
use super::chart_table::chart_data_table;
use super::text::{esc, text_field};

pub(super) const CHART_MARKER: &str = "data-oui-echart";
const EMPTY_CHART: &str = r#"<div class="oui-empty">No chart data.</div></section>"#;
const NO_POSITIVE: &str = r#"<div class="oui-empty">No positive values to chart.</div></section>"#;

fn script_safe_json(option: &Value) -> String {
    option
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

fn chart_header(title: &str, unit: &str) -> String {
    if title.is_empty() && unit.is_empty() {
        return String::new();
    }
    let mut header = String::from(r#"<div class="oui-row">"#);
    if !title.is_empty() {
        header.push_str(&format!("<h3>{}</h3>", esc(title)));
    }
    if !unit.is_empty() {
        header.push_str(&format!(r#"<span class="oui-unit">{}</span>"#, esc(unit)));
    }
    header.push_str("</div>");
    header
}

pub(super) fn render_chart(
    obj: &Map<String, Value>,
    idx: usize,
    default_kind: &'static str,
) -> String {
    let title = text_field(obj.get("title"));
    let spec = chart_spec(obj, default_kind);
    let mut html = String::from(r#"<section class="oui-card oui-chart">"#);
    html.push_str(&chart_header(&title, &spec.unit));
    if spec.is_empty() {
        html.push_str(EMPTY_CHART);
        return html;
    }
    if spec.kind == DONUT && !donut_has_data(&spec) {
        html.push_str(NO_POSITIVE);
        return html;
    }
    let shape = if spec.kind == DONUT {
        " oui-echart-donut"
    } else {
        ""
    };
    html.push_str(&format!(
        r#"<div class="oui-echart{shape}" id="oui-chart-{idx}" {CHART_MARKER} data-kind="{kind}" data-unit="{unit}" role="img" aria-label="{label}"><script type="application/json">{option}</script></div>"#,
        kind = spec.kind,
        unit = esc(&spec.unit),
        label = esc(&title),
        option = script_safe_json(&chart_option(&spec)),
    ));
    html.push_str(&chart_data_table(&spec));
    html.push_str("</section>");
    html
}
