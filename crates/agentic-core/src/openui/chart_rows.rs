use serde_json::{Map, Value};

use super::chart_data::{label_text, parse_num};

const LABEL_KEYS: [&str; 10] = [
    "label",
    "name",
    "x",
    "date",
    "day",
    "time",
    "timestamp",
    "period",
    "category",
    "month",
];
const VALUE_KEYS: [&str; 7] = ["value", "y", "price", "amount", "count", "val", "total"];
const OPEN_KEYS: [&str; 2] = ["open", "o"];
const HIGH_KEYS: [&str; 2] = ["high", "h"];
const LOW_KEYS: [&str; 2] = ["low", "l"];
const CLOSE_KEYS: [&str; 2] = ["close", "c"];
const OHLC_ROW_LEN: usize = 5;
pub(super) const DEFAULT_SERIES: &str = "value";

#[derive(Default)]
pub(super) struct Rows {
    pub labels: Vec<String>,
    pub columns: Vec<(String, Vec<Option<f64>>)>,
    pub candles: Vec<[f64; 4]>,
}

impl Rows {
    fn push_value(&mut self, row: usize, column: &str, value: f64) {
        let index = match self.columns.iter().position(|(name, _)| name == column) {
            Some(index) => index,
            None => {
                self.columns.push((column.to_string(), Vec::new()));
                self.columns.len() - 1
            }
        };
        let values = &mut self.columns[index].1;
        values.resize(row, None);
        values.push(Some(value));
    }

    fn finish(mut self) -> Self {
        let rows = self.labels.len();
        for (_, values) in &mut self.columns {
            values.resize(rows, None);
        }
        self
    }
}

fn find_key<'a>(map: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|key| {
        map.iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(key))
            .map(|(_, value)| value)
    })
}

fn candle_of(map: &Map<String, Value>) -> Option<[f64; 4]> {
    let open = find_key(map, &OPEN_KEYS).and_then(parse_num)?;
    let high = find_key(map, &HIGH_KEYS).and_then(parse_num)?;
    let low = find_key(map, &LOW_KEYS).and_then(parse_num)?;
    let close = find_key(map, &CLOSE_KEYS).and_then(parse_num)?;
    Some([open, close, low, high])
}

fn object_row(rows: &mut Rows, map: &Map<String, Value>, fallback: String) {
    let label_key = LABEL_KEYS
        .iter()
        .find(|key| map.keys().any(|name| name.eq_ignore_ascii_case(key)));
    let label = label_key
        .and_then(|key| find_key(map, &[key]))
        .map(|value| label_text(Some(value)))
        .filter(|label| !label.is_empty())
        .unwrap_or(fallback);
    if let Some(candle) = candle_of(map) {
        rows.labels.push(label);
        rows.candles.push(candle);
        return;
    }
    let row = rows.labels.len();
    if let Some(value) = find_key(map, &VALUE_KEYS).and_then(parse_num) {
        rows.labels.push(label);
        rows.push_value(row, DEFAULT_SERIES, value);
        return;
    }
    let numeric: Vec<(&String, f64)> = map
        .iter()
        .filter(|(name, _)| label_key.is_none_or(|key| !name.eq_ignore_ascii_case(key)))
        .filter_map(|(name, value)| parse_num(value).map(|number| (name, number)))
        .collect();
    if numeric.is_empty() {
        return;
    }
    rows.labels.push(label);
    for (name, value) in numeric {
        rows.push_value(row, name, value);
    }
}

fn array_row(rows: &mut Rows, items: &[Value], fallback: String) {
    let numbers: Vec<Option<f64>> = items.iter().map(parse_num).collect();
    if items.len() == OHLC_ROW_LEN && numbers[1..].iter().all(Option::is_some) {
        let value = |index: usize| numbers[index].unwrap_or_default();
        rows.labels.push(label_text(items.first()));
        rows.candles.push([value(1), value(4), value(3), value(2)]);
        return;
    }
    let row = rows.labels.len();
    if let Some(value) = numbers.get(1).copied().flatten() {
        let label = label_text(items.first());
        rows.labels
            .push(if label.is_empty() { fallback } else { label });
        rows.push_value(row, DEFAULT_SERIES, value);
    } else if let Some(value) = numbers.first().copied().flatten() {
        rows.labels.push(fallback);
        rows.push_value(row, DEFAULT_SERIES, value);
    }
}

pub(super) fn parse_rows(raw: Option<&Value>) -> Rows {
    let mut rows = Rows::default();
    let Some(items) = raw.and_then(Value::as_array) else {
        return rows;
    };
    for (index, item) in items.iter().enumerate() {
        let fallback = format!("#{}", index + 1);
        match item {
            Value::Object(map) => object_row(&mut rows, map, fallback),
            Value::Array(values) => array_row(&mut rows, values, fallback),
            other => {
                if let Some(value) = parse_num(other) {
                    let row = rows.labels.len();
                    rows.labels.push(fallback);
                    rows.push_value(row, DEFAULT_SERIES, value);
                }
            }
        }
    }
    rows.finish()
}
