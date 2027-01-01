use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::render_outputs::OutputDraft;
use super::runtime::AgentRuntime;
use crate::openui::esc;
use crate::output::normalize_output_slug;

const IMAGE_CARD_KIND: &str = "html";
const IMAGE_SLUG_PREFIX: &str = "gambar-";
const MAX_TITLE_CHARS: usize = 60;
const JPEG_MIME: &str = "image/jpeg";
const PNG_MIME: &str = "image/png";
const JPEG_MAGIC: [u8; 3] = [0xFF, 0xD8, 0xFF];
const CARD_STYLE: &str = "html,body{margin:0;height:100%;background:#0b0d12}body{display:grid;place-items:center}.frame{display:grid;gap:10px;width:100%;height:100%;padding:12px;box-sizing:border-box;grid-template-rows:1fr auto}img{width:100%;height:100%;object-fit:contain;border-radius:14px;box-shadow:0 18px 48px rgba(0,0,0,.45)}p{margin:0;color:#9aa4b2;font:13px/1.4 system-ui,sans-serif;text-align:center}";

fn image_mime(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&JPEG_MAGIC) {
        JPEG_MIME
    } else {
        PNG_MIME
    }
}

fn short_title(prompt: &str) -> String {
    let title: String = prompt.trim().chars().take(MAX_TITLE_CHARS).collect();
    if title.is_empty() {
        IMAGE_SLUG_PREFIX.trim_end_matches('-').to_string()
    } else {
        title
    }
}

pub fn image_card_html(prompt: &str, bytes: &[u8]) -> String {
    let caption = esc(prompt.trim());
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{caption}</title><style>{CARD_STYLE}</style></head><body><div class=\"frame\"><img alt=\"{caption}\" src=\"data:{};base64,{}\"><p>{caption}</p></div></body></html>",
        image_mime(bytes),
        STANDARD.encode(bytes)
    )
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn publish_image_card(&mut self, prompt: &str, bytes: &[u8]) -> Result<(), String> {
        let title = short_title(prompt);
        let slug = normalize_output_slug(&format!("{IMAGE_SLUG_PREFIX}{title}"));
        let file = self.artifact_file(&slug)?;
        self.write_artifact(&file, &image_card_html(prompt, bytes))?;
        self.publish_output(OutputDraft {
            slug: &slug,
            title: &title,
            kind: IMAGE_CARD_KIND,
            summary: prompt.trim(),
            path: &file,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_embeds_the_image_and_escapes_the_caption() {
        let html = image_card_html("<cat> & lamp", &[0xFF, 0xD8, 0xFF, 0x00]);
        assert!(html.contains("data:image/jpeg;base64,"));
        assert!(html.contains("&lt;cat&gt; &amp; lamp"));
        assert!(!html.contains("<cat>"));
    }

    #[test]
    fn empty_prompt_gets_a_default_title() {
        assert_eq!(short_title("  "), "gambar");
    }
}
