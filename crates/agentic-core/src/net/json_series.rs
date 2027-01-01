use serde_json::Value;

use super::epoch_time::{is_epoch_millis, readable_span, utc_minute};

const MAX_SERIES_POINTS: usize = 90;
const NOTE_HEADER: &str = "Long arrays were sampled to fit (first, last, lowest and highest points kept; epoch-millisecond timestamps shown as UTC dates, so label every point by its own date):";
const ROOT_PATH: &str = "$";

fn point_value(item: &Value) -> Option<f64> {
    match item {
        Value::Array(fields) => fields.last().and_then(Value::as_f64),
        other => other.as_f64(),
    }
}

fn point_time(item: &Value) -> Option<f64> {
    item.as_array()?
        .first()?
        .as_f64()
        .filter(|value| is_epoch_millis(*value))
}

fn extreme_indices(items: &[Value]) -> Vec<usize> {
    let values: Vec<(usize, f64)> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| point_value(item).map(|value| (index, value)))
        .collect();
    let lowest = values
        .iter()
        .min_by(|left, right| left.1.total_cmp(&right.1));
    let highest = values
        .iter()
        .max_by(|left, right| left.1.total_cmp(&right.1));
    lowest
        .into_iter()
        .chain(highest)
        .map(|(index, _)| *index)
        .collect()
}

fn sampled_indices(items: &[Value], keep: usize) -> Vec<usize> {
    let last = items.len() - 1;
    let mut indices: Vec<usize> = (0..keep).map(|slot| slot * last / (keep - 1)).collect();
    indices.extend(extreme_indices(items));
    indices.sort_unstable();
    indices.dedup();
    indices
}

fn with_readable_time(item: &Value) -> Value {
    let Some(time) = point_time(item) else {
        return item.clone();
    };
    let mut fields = item.as_array().cloned().unwrap_or_default();
    fields[0] = Value::String(utc_minute(time));
    Value::Array(fields)
}

fn time_span(items: &[Value]) -> Option<String> {
    let start = point_time(items.first()?)?;
    let end = point_time(items.last()?)?;
    let spacing = (end - start) / (items.len() - 1) as f64;
    Some(format!(
        ", from {} to {} ({}), one point every {} in the source",
        utc_minute(start),
        utc_minute(end),
        readable_span(end - start),
        readable_span(spacing)
    ))
}

fn sample_series(items: &mut Vec<Value>, path: &str, notes: &mut Vec<String>) {
    let span = time_span(items).unwrap_or_default();
    let kept: Vec<Value> = sampled_indices(items, MAX_SERIES_POINTS)
        .into_iter()
        .map(|index| with_readable_time(&items[index]))
        .collect();
    notes.push(format!(
        "{path} {} -> {} points{span}",
        items.len(),
        kept.len()
    ));
    *items = kept;
}

fn sample_into(value: &mut Value, path: &str, notes: &mut Vec<String>) {
    match value {
        Value::Array(items) if items.len() > MAX_SERIES_POINTS => sample_series(items, path, notes),
        Value::Array(items) => {
            for (index, item) in items.iter_mut().enumerate() {
                sample_into(item, &format!("{path}[{index}]"), notes);
            }
        }
        Value::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                sample_into(field, &format!("{path}.{key}"), notes);
            }
        }
        _ => {}
    }
}

pub fn sample_long_series(value: &mut Value) -> Option<String> {
    let mut notes = Vec::new();
    sample_into(value, ROOT_PATH, &mut notes);
    if notes.is_empty() {
        return None;
    }
    Some(format!("{NOTE_HEADER} {}", notes.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HOUR_MILLIS: i64 = 3_600_000;
    const START_MILLIS: i64 = 1_796_169_600_000;

    #[test]
    fn long_series_keep_both_ends_and_extremes() {
        let mut prices: Vec<Value> = (0..721).map(|hour| json!([hour, hour * 2])).collect();
        prices[7] = json!([7, -50]);
        prices[301] = json!([301, 9_999]);
        let mut body = json!({ "prices": prices, "name": "btc" });
        let note = sample_long_series(&mut body).unwrap();
        let sampled = body["prices"].as_array().unwrap();
        assert_eq!(sampled[0], json!([0, 0]));
        assert_eq!(sampled.last().unwrap(), &json!([720, 1440]));
        assert!(sampled.contains(&json!([7, -50])));
        assert!(sampled.contains(&json!([301, 9_999])));
        assert!(note.contains(&format!("$.prices 721 -> {} points", sampled.len())));
    }

    #[test]
    fn epoch_series_get_utc_dates_and_a_span() {
        let prices: Vec<Value> = (0..181)
            .map(|step| json!([START_MILLIS + step * 4 * HOUR_MILLIS, 100.0 + step as f64]))
            .collect();
        let mut body = json!({ "prices": prices });
        let note = sample_long_series(&mut body).unwrap();
        assert_eq!(body["prices"][0][0], json!("2026-12-02 00:00 UTC"));
        assert!(note.contains("from 2026-12-02 00:00 UTC to 2027-01-01 00:00 UTC (30.0 days)"));
        assert!(note.contains("one point every 4.0 hours"));
    }

    #[test]
    fn short_series_are_left_alone() {
        let mut body = json!({ "values": [1, 2, 3] });
        assert!(sample_long_series(&mut body).is_none());
        assert_eq!(body["values"], json!([1, 2, 3]));
    }
}
