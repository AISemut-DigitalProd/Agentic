use serde_json::{Map, Value};

use super::chart_spec::{ChartSpec, chart_spec};
use super::dispatch::{chart_kind_of, with_props_lifted};
use super::text::text_field;

const TYPE_KEY: &str = "type";
const UNTITLED_CHART: &str = "untitled";
const FIX_HINT: &str = "Send exactly one label per value, each with that point's own date and time (for example \"5 Des 13:00\"), or send `data` rows such as {\"date\": ..., \"price\": ...}. Nothing was rendered; call render_openui again with the corrected chart.";

fn mismatch_in(spec: &ChartSpec) -> Option<(String, usize)> {
    let labels = spec.labels.len();
    if labels == 0 {
        return None;
    }
    if !spec.candles.is_empty() && spec.candles.len() != labels {
        return Some(("candles".to_string(), spec.candles.len()));
    }
    spec.series
        .iter()
        .find(|series| series.values.len() != labels)
        .map(|series| (format!("series \"{}\"", series.name), series.values.len()))
}

fn chart_error(obj: &Map<String, Value>, default_kind: &'static str) -> Option<String> {
    let spec = chart_spec(obj, default_kind);
    let (source, values) = mismatch_in(&spec)?;
    let title = text_field(obj.get("title"));
    let title = if title.is_empty() {
        UNTITLED_CHART.to_string()
    } else {
        title
    };
    Some(format!(
        "Chart \"{title}\": `labels` has {labels} entries but {source} has {values} values, so the points would be drawn against the wrong dates. {FIX_HINT}",
        labels = spec.labels.len(),
    ))
}

fn object_error(obj: &Map<String, Value>) -> Option<String> {
    let lifted = with_props_lifted(obj);
    let type_name = lifted.get(TYPE_KEY).and_then(Value::as_str).unwrap_or("");
    if let Some(kind) = chart_kind_of(type_name) {
        return chart_error(&lifted, kind);
    }
    obj.values().find_map(chart_label_mismatch)
}

pub(super) fn chart_label_mismatch(value: &Value) -> Option<String> {
    match value {
        Value::Object(obj) => object_error(obj),
        Value::Array(items) => items.iter().find_map(chart_label_mismatch),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn fewer_labels_than_values_is_reported() {
        let spec = json!({"components": [{"type": "card", "children": [{
            "type": "line_chart",
            "title": "BTC",
            "data": {"labels": ["2 Des", "3 Des"], "series": [{"name": "USD", "data": [1.0, 2.0, 3.0]}]}
        }]}]});
        let error = chart_label_mismatch(&spec).expect("mismatch");
        assert!(error.contains("`labels` has 2 entries"));
        assert!(error.contains("has 3 values"));
    }

    #[test]
    fn matching_labels_and_rows_pass() {
        let spec = json!({"components": [
            {"type": "line_chart", "labels": ["a", "b"], "values": [1, 2]},
            {"type": "bar_chart", "data": [{"date": "a", "price": 1}, {"date": "b", "price": 2}]}
        ]});
        assert!(chart_label_mismatch(&spec).is_none());
    }
}
