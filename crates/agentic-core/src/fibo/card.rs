use super::response::safe_https;
use super::run::FiboResult;
use crate::openui::esc;

const TEMPLATE: &str = include_str!("../../assets/fibo/card.html");
const EMPTY_JSON: &str = "{}";

pub fn wrap_fibo_output_html(title: &str, result: &FiboResult) -> String {
    let title_html = esc(title);
    let note_html = esc(&result.note);
    let json = serde_json::to_string_pretty(&result.structured_prompt)
        .unwrap_or_else(|_| EMPTY_JSON.to_string());
    let media = match result.image_url.as_deref() {
        Some(url) if safe_https(url) => format!(
            r#"<figure class="frame"><img src="{}" alt="{title_html}" loading="lazy"></figure>"#,
            esc(url)
        ),
        _ => format!(
            r#"<div class="placeholder"><b>Schema-only preview</b><span>{note_html}</span></div>"#
        ),
    };
    TEMPLATE
        .replace("{{MEDIA}}", &media)
        .replace("{{PROVIDER}}", &esc(&result.provider))
        .replace("{{NOTE}}", &note_html)
        .replace("{{JSON}}", &esc(&json))
        .replace("{{TITLE}}", &title_html)
}
