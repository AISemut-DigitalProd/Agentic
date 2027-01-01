use serde_json::{Map, Value};

use super::text::{array, esc, text_field};

const ITEM_KEYS: [&str; 5] = ["items", "cards", "stats", "kpis", "metrics"];
const LABEL_KEYS: [&str; 3] = ["label", "title", "name"];
const DELTA_KEYS: [&str; 5] = ["delta", "change", "note", "caption", "subtitle"];
const TREND_KEY: &str = "trend";
const UP: &str = "up";
const DOWN: &str = "down";
const NEUTRAL: &str = "neutral";
const NO_STATS: &str = r#"<div class="oui-empty">No stats to show.</div>"#;

fn first_text(item: &Map<String, Value>, keys: &[&str]) -> String {
    keys.iter()
        .map(|key| text_field(item.get(*key)))
        .find(|text| !text.is_empty())
        .unwrap_or_default()
}

fn kpi_items(obj: &Map<String, Value>) -> &[Value] {
    ITEM_KEYS
        .iter()
        .map(|key| array(obj, key))
        .find(|items| !items.is_empty())
        .unwrap_or(&[])
}

fn render_kpi(item: &Map<String, Value>) -> String {
    let trend_text = text_field(item.get(TREND_KEY));
    let trend = match trend_text.as_str() {
        UP => UP,
        DOWN => DOWN,
        _ => NEUTRAL,
    };
    let mut delta = first_text(item, &DELTA_KEYS);
    if delta.is_empty() && trend == NEUTRAL {
        delta = trend_text;
    }
    format!(
        r#"<div class="oui-kpi"><div class="oui-kpi-label">{label}</div><div class="oui-kpi-value">{value}</div><div class="oui-delta {trend}">{delta}</div></div>"#,
        label = esc(&first_text(item, &LABEL_KEYS)),
        value = esc(&text_field(item.get("value"))),
        delta = esc(&delta),
    )
}

pub(super) fn render_kpis(obj: &Map<String, Value>) -> String {
    let items = kpi_items(obj);
    if items.is_empty() {
        return NO_STATS.to_string();
    }
    let mut html = String::from(r#"<section class="oui-kpis">"#);
    for item in items.iter().filter_map(Value::as_object) {
        html.push_str(&render_kpi(item));
    }
    html.push_str("</section>");
    html
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn cards_with_titles_render_as_stats() {
        let spec = json!({"cards": [{"title": "Harga Awal", "value": "$60,014.32", "trend": "2026-12-02"}]});
        let html = render_kpis(spec.as_object().unwrap());
        assert!(html.contains("Harga Awal"));
        assert!(html.contains("$60,014.32"));
        assert!(html.contains("2026-12-02"));
        assert!(!html.contains("No stats"));
    }

    #[test]
    fn items_keep_trend_direction() {
        let spec = json!({"items": [{"label": "Change", "value": "-17%", "delta": "30d", "trend": "down"}]});
        let html = render_kpis(spec.as_object().unwrap());
        assert!(html.contains("oui-delta down"));
    }
}
