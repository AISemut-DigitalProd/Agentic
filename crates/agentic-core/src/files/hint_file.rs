use std::fs;
use std::path::Path;

use super::jail::resolve_under;

pub const HINT_FILENAME: &str = "AGENTS.md";
pub const MAX_HINT_CHARS: usize = 32_000;
const HEAD_CHARS: usize = 22_400;
const TAIL_CHARS: usize = 6_400;
const HEADER_TEMPLATE: &str = "[Subdirectory context discovered: ";
const TRUNCATION_TEMPLATE: &str =
    "\n\n[... truncated {omitted} characters, read_file {path} for the full text ...]\n\n";

pub(super) fn load_hint(root: &Path, directory: &Path) -> Option<String> {
    let candidate = directory.join(HINT_FILENAME);
    let resolved = resolve_under(root, candidate.to_str()?).ok()?;
    if !resolved.is_file() {
        return None;
    }
    let content = fs::read_to_string(&resolved).ok()?;
    let content = content.trim();
    if content.is_empty() {
        return None;
    }
    let display = candidate.strip_prefix(root).ok()?.to_string_lossy();
    Some(format!(
        "{HEADER_TEMPLATE}{display}]\n{}",
        cap_hint(content, &display)
    ))
}

pub(crate) fn cap_hint(content: &str, display: &str) -> String {
    let total = content.chars().count();
    if total <= MAX_HINT_CHARS {
        return content.to_string();
    }
    let head: String = content.chars().take(HEAD_CHARS).collect();
    let tail: String = content.chars().skip(total - TAIL_CHARS).collect();
    let marker = TRUNCATION_TEMPLATE
        .replace("{omitted}", &(total - HEAD_CHARS - TAIL_CHARS).to_string())
        .replace("{path}", display);
    format!("{head}{marker}{tail}")
}
