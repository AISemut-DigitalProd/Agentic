use serde_json::{Map, Value};

use super::dispatch::render_components;
use super::text::{array, esc, text_field};

pub(super) fn render_tabs(
    obj: &Map<String, Value>,
    idx: usize,
    depth: usize,
    counter: &mut usize,
) -> String {
    let items = array(obj, "items");
    if items.is_empty() {
        return r#"<div class="oui-empty">No tabs to show.</div>"#.to_string();
    }
    let mut html =
        String::from(r#"<section class="oui-card"><div class="oui-tabs" data-oui-tabs>"#);
    html.push_str(r#"<div class="oui-tabbar" role="tablist">"#);
    for (i, item) in items.iter().enumerate() {
        let Some(item) = item.as_object() else {
            continue;
        };
        let label = {
            let label = text_field(item.get("label"));
            if label.is_empty() {
                format!("Tab {}", i + 1)
            } else {
                label
            }
        };
        let selected = if i == 0 { "true" } else { "false" };
        let on = if i == 0 { " on" } else { "" };
        html.push_str(&format!(
            r#"<button type="button" class="oui-tab{on}" role="tab" aria-selected="{selected}" data-oui-tab="oui-tab-{idx}-{i}">{label}</button>"#,
            on = on,
            selected = selected,
            idx = idx,
            i = i,
            label = esc(&label),
        ));
    }
    html.push_str("</div>");
    for (i, item) in items.iter().enumerate() {
        let Some(item) = item.as_object() else {
            continue;
        };
        let hidden = if i == 0 { "" } else { " hidden" };
        html.push_str(&format!(
            r#"<div class="oui-panel" role="tabpanel" data-oui-panel="oui-tab-{idx}-{i}"{hidden}>"#,
            idx = idx,
            i = i,
            hidden = hidden,
        ));
        let content = item.get("content").and_then(Value::as_str).unwrap_or("");
        if !content.trim().is_empty() {
            html.push_str(&format!("<p>{}</p>", esc(content)));
        }
        let children = array(item, "children");
        if !children.is_empty() {
            html.push_str(&render_components(children, depth + 1, counter));
        }
        html.push_str("</div>");
    }
    html.push_str("</div></section>");
    html
}

pub(super) fn render_timeline(obj: &Map<String, Value>) -> String {
    let title = text_field(obj.get("title"));
    let mut html = String::from(r#"<section class="oui-card">"#);
    if !title.is_empty() {
        html.push_str(&format!("<h3>{}</h3>", esc(&title)));
    }
    html.push_str(r#"<ol class="oui-timeline">"#);
    for item in array(obj, "items") {
        let Some(item) = item.as_object() else {
            continue;
        };
        let status_raw = text_field(item.get("status"));
        let status = match status_raw.to_ascii_lowercase().as_str() {
            "done" | "complete" | "completed" | "success" => "done",
            "active" | "running" | "in_progress" | "in-progress" => "active",
            "warn" | "warning" | "pending" => "warn",
            "danger" | "error" | "failed" | "blocked" => "danger",
            _ => "idle",
        };
        let detail = text_field(item.get("detail"));
        let detail_html = if detail.is_empty() {
            String::new()
        } else {
            format!(r#"<div class="oui-tl-detail">{}</div>"#, esc(&detail))
        };
        let status_chip = if status_raw.is_empty() {
            String::new()
        } else {
            format!(
                r#"<span class="oui-chip {status}">{}</span>"#,
                esc(&status_raw)
            )
        };
        html.push_str(&format!(
            r#"<li class="oui-tl {status}"><span class="oui-tl-dot" aria-hidden="true"></span><div class="oui-tl-time">{time}</div><div class="oui-tl-body"><div class="oui-tl-title">{item_title}</div>{detail}{chip}</div></li>"#,
            status = status,
            time = esc(&text_field(item.get("time"))),
            item_title = esc(&text_field(item.get("title"))),
            detail = detail_html,
            chip = status_chip,
        ));
    }
    html.push_str("</ol></section>");
    html
}
