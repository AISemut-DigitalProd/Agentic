use serde_json::Value;

use super::epoch::epoch_label;
use super::text::text_field;

pub(super) const LINE: &str = "line";
pub(super) const AREA: &str = "area";
pub(super) const BAR: &str = "bar";
pub(super) const DONUT: &str = "donut";
pub(super) const SCATTER: &str = "scatter";
pub(super) const CANDLESTICK: &str = "candlestick";

pub(super) fn chart_kind_named(raw: &str) -> Option<&'static str> {
    let kind = match raw.trim().to_ascii_lowercase().as_str() {
        "line" | "line_chart" | "spline" | "timeseries" => LINE,
        "area" | "area_chart" => AREA,
        "donut" | "pie" | "doughnut" | "donut_chart" | "pie_chart" | "doughnut_chart" => DONUT,
        "bar" | "column" | "bar_chart" | "column_chart" | "histogram" => BAR,
        "scatter" | "scatter_chart" | "bubble" => SCATTER,
        "candlestick" | "candlestick_chart" | "candle" | "ohlc" | "ohlc_chart" | "kline" => {
            CANDLESTICK
        }
        _ => return None,
    };
    Some(kind)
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

pub(super) fn label_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::Number(number)) => number
            .as_f64()
            .and_then(epoch_label)
            .unwrap_or_else(|| number.to_string()),
        other => text_field(other),
    }
}

pub(super) fn text_list(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|items| items.iter().map(|item| label_text(Some(item))).collect())
        .unwrap_or_default()
}
