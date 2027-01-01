use serde_json::{Map, Value};

use super::blocks::{render_card, render_hero, render_kpis};
use super::chart::render_chart;
use super::chart_data::{AREA, BAR, CANDLESTICK, DONUT, LINE, SCATTER};
use super::sections::{render_tabs, render_timeline};
use super::table::render_table;
use super::text::esc;
use super::text_blocks::{render_callout, render_code, render_grid, render_list};

const MAX_DEPTH: usize = 8;
const PROPS_KEY: &str = "props";

pub(super) fn render_components(items: &[Value], depth: usize, counter: &mut usize) -> String {
    if depth > MAX_DEPTH {
        return String::new();
    }
    let mut out = String::new();
    for item in items {
        out.push_str(&render_component(item, depth, counter));
    }
    out
}

fn with_props_lifted(obj: &Map<String, Value>) -> Map<String, Value> {
    let mut lifted = obj.clone();
    if let Some(Value::Object(props)) = obj.get(PROPS_KEY) {
        for (key, value) in props {
            lifted.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
    lifted
}

pub(super) fn render_component(component: &Value, depth: usize, counter: &mut usize) -> String {
    let Some(original) = component.as_object() else {
        return String::new();
    };
    let lifted = with_props_lifted(original);
    let obj = &lifted;
    let idx = *counter;
    *counter += 1;
    let kind = obj.get("type").and_then(Value::as_str).unwrap_or("");
    match kind {
        "hero" => render_hero(obj),
        "kpi_grid" | "stats" => render_kpis(obj),
        "card" => render_card(obj, depth, counter),
        "table" => render_table(obj, idx),
        "chart" | "bar_chart" | "column_chart" => render_chart(obj, idx, BAR),
        "line" | "line_chart" => render_chart(obj, idx, LINE),
        "area" | "area_chart" => render_chart(obj, idx, AREA),
        "scatter_chart" => render_chart(obj, idx, SCATTER),
        "candlestick_chart" | "candlestick" | "ohlc_chart" => render_chart(obj, idx, CANDLESTICK),
        "donut" | "pie" | "donut_chart" | "pie_chart" | "doughnut_chart" => {
            render_chart(obj, idx, DONUT)
        }
        "tabs" => render_tabs(obj, idx, depth, counter),
        "timeline" => render_timeline(obj),
        "callout" => render_callout(obj),
        "code" => render_code(obj),
        "list" => render_list(obj),
        "grid" => render_grid(obj, depth, counter),
        other => format!(
            r#"<div class="oui-empty">Unsupported OpenUI component type: {}</div>"#,
            esc(if other.is_empty() {
                "(missing type)"
            } else {
                other
            })
        ),
    }
}
