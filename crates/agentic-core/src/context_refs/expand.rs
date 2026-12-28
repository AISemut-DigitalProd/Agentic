use std::path::Path;

use super::blocks::{Block, file_block, folder_block, text_block};
use super::parse::{RefKind, Reference, parse_references};
use super::ports::{DiffPort, UrlPort};

pub const MAX_EXPANDED_REFERENCES: usize = 16;
pub const HARD_LIMIT_DIVISOR: usize = 2;
pub const SOFT_LIMIT_DIVISOR: usize = 4;
const CHARS_PER_TOKEN: usize = 4;
const WARNINGS_HEADER: &str = "\n\n--- Context Warnings ---\n";
const CONTEXT_HEADER: &str = "\n\n--- Attached Context ---\n\n";
const DIFF_LABEL: &str = "git diff";
const STAGED_LABEL: &str = "git diff --staged";
const EMPTY_DIFF: &str = "(no output)";

pub struct ContextPorts<'a> {
    pub diff: &'a dyn DiffPort,
    pub url: &'a dyn UrlPort,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpandedMessage {
    pub message: String,
    pub original_message: String,
    pub references: Vec<Reference>,
    pub warnings: Vec<String>,
    pub injected_tokens: usize,
    pub expanded: usize,
    pub blocked: bool,
}

impl ExpandedMessage {
    pub fn attached_context(&self) -> &str {
        self.message
            .strip_prefix(self.original_message.trim_start())
            .unwrap_or_default()
            .trim()
    }
}

pub fn estimate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(CHARS_PER_TOKEN)
}

async fn resolve_block(
    reference: &Reference,
    cwd: &Path,
    oversize_tokens: usize,
    ports: &ContextPorts<'_>,
) -> Result<Block, String> {
    match reference.kind {
        RefKind::File => file_block(reference, cwd, oversize_tokens),
        RefKind::Folder => folder_block(reference, cwd),
        RefKind::Diff | RefKind::Staged => {
            let staged = reference.kind == RefKind::Staged;
            let label = if staged { STAGED_LABEL } else { DIFF_LABEL };
            let output = ports.diff.diff(staged).await?;
            let content = output.trim();
            let content = if content.is_empty() {
                EMPTY_DIFF
            } else {
                content
            };
            Ok(text_block(label, content, "diff"))
        }
        RefKind::Url => {
            let fetched = ports.url.fetch(&reference.value).await?;
            let content = fetched.trim();
            if content.is_empty() {
                return Err("no content extracted".to_string());
            }
            Ok(text_block(&reference.raw, content, ""))
        }
    }
}

fn compose(original: &str, warnings: &[String], blocks: &[String]) -> String {
    let mut message = original.to_string();
    if !warnings.is_empty() {
        message.push_str(WARNINGS_HEADER);
        message.push_str(
            &warnings
                .iter()
                .map(|warning| format!("- {warning}"))
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    if !blocks.is_empty() {
        message.push_str(CONTEXT_HEADER);
        message.push_str(&blocks.join("\n\n"));
    }
    message.trim().to_string()
}

pub async fn expand_references(
    message: &str,
    cwd: &Path,
    context_tokens: usize,
    ports: &ContextPorts<'_>,
) -> ExpandedMessage {
    let references = parse_references(message);
    let hard_limit = context_tokens / HARD_LIMIT_DIVISOR;
    let soft_limit = context_tokens / SOFT_LIMIT_DIVISOR;
    let mut warnings = Vec::new();
    let mut blocks = Vec::new();
    let mut injected_tokens = 0;
    for reference in references.iter().take(MAX_EXPANDED_REFERENCES) {
        match resolve_block(reference, cwd, hard_limit, ports).await {
            Ok(block) => {
                injected_tokens += block.tokens;
                blocks.push(block.text);
            }
            Err(error) => warnings.push(format!("{}: {error}", reference.raw)),
        }
    }
    for reference in references.iter().skip(MAX_EXPANDED_REFERENCES) {
        warnings.push(format!(
            "{}: not expanded (maximum {MAX_EXPANDED_REFERENCES} @-references per message)",
            reference.raw
        ));
    }
    let blocked = injected_tokens > hard_limit;
    if blocked {
        warnings.push(format!(
            "@ context injection refused: {injected_tokens} tokens exceeds the 50% hard limit ({hard_limit})."
        ));
        blocks.clear();
    } else if injected_tokens > soft_limit {
        warnings.push(format!(
            "@ context injection warning: {injected_tokens} tokens exceeds the 25% soft limit ({soft_limit})."
        ));
    }
    ExpandedMessage {
        message: compose(message, &warnings, &blocks),
        original_message: message.to_string(),
        expanded: blocks.len(),
        references,
        warnings,
        injected_tokens: if blocked { 0 } else { injected_tokens },
        blocked,
    }
}
