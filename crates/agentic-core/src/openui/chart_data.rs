use serde_json::{Map, Value};

use super::text::{array, text_field};

pub(super) fn chart_kind(obj: &Map<String, Value>, default_kind: &str) -> &'static str {
    let raw = ["chart_type", "chartType", "kind", "variant"]
        .iter()
        .find_map(|key| obj.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(default_kind);
    match raw.to_ascii_lowercase().as_str() {
        "line" | "area" | "area_chart" | "line_chart" => "line",
        "donut" | "pie" | "doughnut" | "donut_chart" | "pie_chart" | "doughnut_chart" => "donut",
        "bar" | "column" | "bar_chart" | "column_chart" => "bar",
        _ => "bar",
    }
}

pub(super) fn parse_num(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => {
            let cleaned: String = text
                .chars()
                .filter(|ch| ch.is_ascii_digit() || matches!(ch, '-' | '+' | '.' | ','))
                .collect();
            let cleaned = cleaned.replace(',', "");
            if cleaned.is_empty() || cleaned == "-" || cleaned == "." {
                return None;
            }
            cleaned.parse::<f64>().ok()
        }
        _ => None,
    }
}

pub(super) fn points_data(raw: Option<&Value>) -> (Vec<String>, Vec<f64>) {
    let Some(raw) = raw else {
        return (Vec::new(), Vec::new());
    };
    if let Some(map) = raw.as_object() {
        let labels = array(map, "labels")
            .iter()
            .map(|value| text_field(Some(value)))
            .collect();
        let values = array(map, "values").iter().filter_map(parse_num).collect();
        return (labels, values);
    }
    let items = match raw.as_array() {
        Some(items) => items,
        None => return (Vec::new(), Vec::new()),
    };
    let mut labels = Vec::new();
    let mut values = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let fallback = format!("#{}", i + 1);
        if let Some(map) = item.as_object() {
            let label = ["label", "name", "x", "date", "day", "time", "category"]
                .iter()
                .find_map(|key| map.get(*key).map(|value| text_field(Some(value))))
                .filter(|label| !label.is_empty())
                .unwrap_or_else(|| fallback.clone());
            let Some(value) = ["value", "y", "price", "amount", "count", "val"]
                .iter()
                .find_map(|key| map.get(*key))
                .and_then(parse_num)
            else {
                continue;
            };
            labels.push(label);
            values.push(value);
        } else if let Some(pair) = item.as_array() {
            if let Some(value) = pair.get(1).and_then(parse_num) {
                let label = text_field(pair.first());
                labels.push(if label.is_empty() { fallback } else { label });
                values.push(value);
            } else if let Some(value) = pair.first().and_then(parse_num) {
                labels.push(fallback);
                values.push(value);
            }
        } else if let Some(value) = parse_num(item) {
            labels.push(fallback);
            values.push(value);
        }
    }
    (labels, values)
}

pub(super) fn chart_data(obj: &Map<String, Value>) -> (Vec<String>, Vec<f64>, String) {
    let mut labels: Vec<String> = array(obj, "labels")
        .iter()
        .map(|value| text_field(Some(value)))
        .collect();
    let mut values: Vec<f64> = array(obj, "values").iter().filter_map(parse_num).collect();
    let mut unit = text_field(obj.get("unit"));
    if values.is_empty()
        && let Some(series) = array(obj, "series").first().and_then(Value::as_object)
    {
        if unit.is_empty() {
            unit = text_field(series.get("name"));
        }
        if labels.is_empty() {
            labels = array(series, "labels")
                .iter()
                .map(|value| text_field(Some(value)))
                .collect();
        }
        let (series_labels, series_values) =
            points_data(series.get("data").or_else(|| series.get("values")));
        if labels.is_empty() {
            labels = series_labels;
        }
        values = series_values;
    }
    if values.is_empty() {
        let (point_labels, point_values) =
            points_data(obj.get("data").or_else(|| obj.get("points")));
        if labels.is_empty() {
            labels = point_labels;
        }
        values = point_values;
    }
    (labels, values, unit)
}
