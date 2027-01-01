use serde_json::Value;

const MAX_SERIES_POINTS: usize = 90;
const NOTE_HEADER: &str = "Long arrays were sampled evenly to fit (first and last points kept):";
const ROOT_PATH: &str = "$";

fn evenly_sampled(items: &[Value], keep: usize) -> Vec<Value> {
    let last = items.len() - 1;
    (0..keep)
        .map(|slot| items[slot * last / (keep - 1)].clone())
        .collect()
}

fn sample_into(value: &mut Value, path: &str, notes: &mut Vec<String>) {
    match value {
        Value::Array(items) => {
            if items.len() > MAX_SERIES_POINTS {
                notes.push(format!(
                    "{path} {} -> {MAX_SERIES_POINTS} points",
                    items.len()
                ));
                *items = evenly_sampled(items, MAX_SERIES_POINTS);
                return;
            }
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

    #[test]
    fn long_series_keep_both_ends_and_are_reported() {
        let prices: Vec<Value> = (0..721).map(|hour| json!([hour, hour * 2])).collect();
        let mut body = json!({ "prices": prices, "name": "btc" });
        let note = sample_long_series(&mut body).unwrap();
        let sampled = body["prices"].as_array().unwrap();
        assert_eq!(sampled.len(), MAX_SERIES_POINTS);
        assert_eq!(sampled[0], json!([0, 0]));
        assert_eq!(sampled[MAX_SERIES_POINTS - 1], json!([720, 1440]));
        assert!(note.contains("$.prices 721 -> 90 points"));
    }

    #[test]
    fn short_series_are_left_alone() {
        let mut body = json!({ "values": [1, 2, 3] });
        assert!(sample_long_series(&mut body).is_none());
        assert_eq!(body["values"], json!([1, 2, 3]));
    }
}
