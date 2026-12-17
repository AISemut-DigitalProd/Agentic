use serde_json::{Map, Value};

use super::dispatch::render_components;
use super::text::{array, esc, text_field};

pub(super) fn render_callout(obj: &Map<String, Value>) -> String {
    let tone = match obj.get("tone").and_then(Value::as_str).unwrap_or("info") {
        "success" => "success",
        "warn" | "warning" => "warn",
        "danger" | "error" => "danger",
        _ => "info",
    };
    let title = text_field(obj.get("title"));
    let body = obj.get("body").and_then(Value::as_str).unwrap_or("");
    let mut html = format!(r#"<aside class="oui-callout {tone}" role="note">"#);
    if !title.is_empty() {
        html.push_str(&format!("<strong>{}</strong>", esc(&title)));
    }
    if !body.trim().is_empty() {
        html.push_str(&format!("<p>{}</p>", esc(body)));
    }
    html.push_str("</aside>");
    html
}

pub(super) fn render_code(obj: &Map<String, Value>) -> String {
    let language = text_field(obj.get("language"));
    let code = obj.get("code").and_then(Value::as_str).unwrap_or("");
    let caption = text_field(obj.get("caption"));
    let mut html = String::from(r#"<section class="oui-card">"#);
    if !caption.is_empty() || !language.is_empty() {
        html.push_str(r#"<div class="oui-row">"#);
        if !caption.is_empty() {
            html.push_str(&format!("<h3>{}</h3>", esc(&caption)));
        }
        if !language.is_empty() {
            html.push_str(&format!(
                r#"<span class="oui-lang">{}</span>"#,
                esc(&language)
            ));
        }
        html.push_str("</div>");
    }
    html.push_str(&format!(
        r#"<pre class="oui-code"><code>{}</code></pre>"#,
        esc(code)
    ));
    html.push_str("</section>");
    html
}

pub(super) fn render_list(obj: &Map<String, Value>) -> String {
    let title = text_field(obj.get("title"));
    let mut html = String::from(r#"<section class="oui-card">"#);
    if !title.is_empty() {
        html.push_str(&format!("<h3>{}</h3>", esc(&title)));
    }
    html.push_str(r#"<ul class="oui-list">"#);
    for item in array(obj, "items") {
        html.push_str(&format!("<li>{}</li>", esc(&text_field(Some(item)))));
    }
    html.push_str("</ul></section>");
    html
}

pub(super) fn render_grid(obj: &Map<String, Value>, depth: usize, counter: &mut usize) -> String {
    let columns = obj.get("columns").and_then(Value::as_u64).unwrap_or(2);
    let class = if columns >= 3 {
        "oui-grid3"
    } else {
        "oui-grid2"
    };
    format!(
        r#"<div class="{class}">{children}</div>"#,
        children = render_components(array(obj, "children"), depth + 1, counter),
    )
}
