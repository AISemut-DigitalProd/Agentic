use serde_json::{Map, Value};

use super::dispatch::render_components;
use super::text::{array, esc, text_field};

pub(super) fn render_hero(obj: &Map<String, Value>) -> String {
    let title = text_field(obj.get("title"));
    let subtitle = text_field(obj.get("subtitle"));
    let badge = text_field(obj.get("badge"));
    let mut html = String::from(r#"<section class="oui-hero">"#);
    if !badge.is_empty() {
        html.push_str(&format!(
            r#"<span class="oui-badge">{}</span>"#,
            esc(&badge)
        ));
    }
    if !title.is_empty() {
        html.push_str(&format!("<h2>{}</h2>", esc(&title)));
    }
    if !subtitle.is_empty() {
        html.push_str(&format!("<p>{}</p>", esc(&subtitle)));
    }
    html.push_str("</section>");
    html
}

pub(super) fn render_kpis(obj: &Map<String, Value>) -> String {
    let items = array(obj, "items");
    if items.is_empty() {
        return r#"<div class="oui-empty">No stats to show.</div>"#.to_string();
    }
    let mut html = String::from(r#"<section class="oui-kpis">"#);
    for item in items {
        let Some(item) = item.as_object() else {
            continue;
        };
        let trend = match item.get("trend").and_then(Value::as_str).unwrap_or("") {
            "up" => "up",
            "down" => "down",
            _ => "neutral",
        };
        html.push_str(&format!(
            r#"<div class="oui-kpi"><div class="oui-kpi-label">{label}</div><div class="oui-kpi-value">{value}</div><div class="oui-delta {trend}">{delta}</div></div>"#,
            label = esc(&text_field(item.get("label"))),
            value = esc(&text_field(item.get("value"))),
            delta = esc(&text_field(item.get("delta"))),
            trend = trend,
        ));
    }
    html.push_str("</section>");
    html
}

pub(super) fn render_card(obj: &Map<String, Value>, depth: usize, counter: &mut usize) -> String {
    let title = text_field(obj.get("title"));
    let subtitle = text_field(obj.get("subtitle"));
    let badge = text_field(obj.get("badge"));
    let body = obj.get("body").and_then(Value::as_str).unwrap_or("");
    let mut html = String::from(r#"<section class="oui-card">"#);
    if !title.is_empty() || !badge.is_empty() {
        html.push_str(r#"<div class="oui-card-head">"#);
        if !title.is_empty() {
            html.push_str(&format!("<h3>{}</h3>", esc(&title)));
        }
        if !badge.is_empty() {
            html.push_str(&format!(
                r#"<span class="oui-badge">{}</span>"#,
                esc(&badge)
            ));
        }
        html.push_str("</div>");
    }
    if !subtitle.is_empty() {
        html.push_str(&format!(r#"<p class="oui-sub">{}</p>"#, esc(&subtitle)));
    }
    if !body.trim().is_empty() {
        html.push_str(&format!(r#"<div class="oui-body">{}</div>"#, esc(body)));
    }
    let children = array(obj, "children");
    if !children.is_empty() {
        html.push_str(&format!(
            r#"<div class="oui-stack">{}</div>"#,
            render_components(children, depth + 1, counter)
        ));
    }
    html.push_str("</section>");
    html
}
