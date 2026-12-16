use agentic_core::context::SNAPSHOT_TEXT_CHARS;

const SNAPSHOT_TEXT_TEMPLATE: &str = include_str!("../../assets/js/snapshot_text.js");
const CHARS_TOKEN: &str = "__SNAPSHOT_TEXT_CHARS__";

pub fn snapshot_text_js() -> String {
    SNAPSHOT_TEXT_TEMPLATE.replace(CHARS_TOKEN, &SNAPSHOT_TEXT_CHARS.to_string())
}
