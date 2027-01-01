use serde_json::{Map, Value};

use super::chart_data::{CANDLESTICK, LINE, chart_kind_named, parse_num, text_list};
use super::chart_rows::{DEFAULT_SERIES, Rows, parse_rows};
use super::text::{array, text_field};

const KIND_KEYS: [&str; 4] = ["chart_type", "chartType", "kind", "variant"];
const SERIES_KEYS: [&str; 2] = ["series", "datasets"];
const ROW_KEYS: [&str; 3] = ["data", "points", "rows"];
const SERIES_ROW_KEYS: [&str; 2] = ["data", "values"];
const SERIES_NAME_KEYS: [&str; 2] = ["name", "label"];
const NESTED_DATA_KEY: &str = "data";

pub(super) struct ChartSeries {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

pub(super) struct ChartSpec {
    pub kind: &'static str,
    pub labels: Vec<String>,
    pub series: Vec<ChartSeries>,
    pub candles: Vec<[f64; 4]>,
    pub unit: String,
}

impl ChartSpec {
    pub fn is_empty(&self) -> bool {
        self.candles.is_empty() && self.series.iter().all(|series| series.values.is_empty())
    }

    pub fn point_count(&self) -> usize {
        self.labels.len().max(self.candles.len())
    }
}

fn first_of<'a>(obj: &'a Map<String, Value>, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|key| obj.get(*key))
}

fn named_series(rows: Rows, name: &str) -> Vec<ChartSeries> {
    let single = rows.columns.len() == 1;
    rows.columns
        .into_iter()
        .map(|(column, values)| ChartSeries {
            name: if single && !name.is_empty() {
                name.to_string()
            } else {
                column
            },
            values,
        })
        .collect()
}

fn from_series_list(obj: &Map<String, Value>, spec: &mut ChartSpec) {
    let list = SERIES_KEYS
        .iter()
        .map(|key| array(obj, key))
        .find(|items| !items.is_empty());
    for entry in list.unwrap_or(&[]).iter().filter_map(Value::as_object) {
        let name = text_field(first_of(entry, &SERIES_NAME_KEYS));
        let rows = parse_rows(first_of(entry, &SERIES_ROW_KEYS));
        if spec.labels.is_empty() {
            spec.labels = text_list(entry.get("labels"));
        }
        if spec.labels.is_empty() {
            spec.labels.clone_from(&rows.labels);
        }
        if spec.candles.is_empty() {
            spec.candles.clone_from(&rows.candles);
        }
        spec.series.extend(named_series(rows, &name));
    }
}

fn from_rows(obj: &Map<String, Value>, spec: &mut ChartSpec) {
    let rows = parse_rows(first_of(obj, &ROW_KEYS));
    if spec.labels.is_empty() {
        spec.labels.clone_from(&rows.labels);
    }
    spec.candles = rows.candles.clone();
    let name = spec.unit.clone();
    spec.series = named_series(rows, &name);
}

fn declared_kind(obj: &Map<String, Value>) -> Option<&'static str> {
    KIND_KEYS
        .iter()
        .filter_map(|key| obj.get(*key).and_then(Value::as_str))
        .find_map(chart_kind_named)
}

fn fill_from(source: &Map<String, Value>, spec: &mut ChartSpec) {
    if spec.labels.is_empty() {
        spec.labels = text_list(source.get("labels"));
    }
    if spec.unit.is_empty() {
        spec.unit = text_field(source.get("unit"));
    }
    let values: Vec<Option<f64>> = array(source, "values").iter().map(parse_num).collect();
    if values.iter().any(Option::is_some) {
        spec.series.push(ChartSeries {
            name: spec.unit.clone(),
            values,
        });
    }
    if spec.is_empty() {
        from_series_list(source, spec);
    }
    if spec.is_empty() {
        from_rows(source, spec);
    }
}

pub(super) fn chart_spec(obj: &Map<String, Value>, default_kind: &'static str) -> ChartSpec {
    let mut spec = ChartSpec {
        kind: declared_kind(obj).unwrap_or(default_kind),
        labels: Vec::new(),
        series: Vec::new(),
        candles: Vec::new(),
        unit: String::new(),
    };
    fill_from(obj, &mut spec);
    if let Some(nested) = obj.get(NESTED_DATA_KEY).and_then(Value::as_object)
        && spec.is_empty()
    {
        fill_from(nested, &mut spec);
    }
    if !spec.candles.is_empty() && spec.series.is_empty() {
        spec.kind = CANDLESTICK;
    }
    if spec.kind == CANDLESTICK && spec.candles.is_empty() {
        spec.kind = LINE;
    }
    if spec.unit.is_empty() && spec.series.len() == 1 && spec.series[0].name != DEFAULT_SERIES {
        spec.unit = spec.series[0].name.clone();
    }
    spec
}
