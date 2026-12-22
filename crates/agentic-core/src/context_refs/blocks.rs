use std::fs;
use std::path::Path;

use super::expand::estimate_tokens;
use super::folder::build_folder_listing;
use super::parse::Reference;
use super::sensitive::ensure_allowed;
use crate::files::resolve_under;

const BINARY_SNIFF_BYTES: usize = 4096;
const BINARY_REASON: &str = "binary file, not inlined as text.";
const OVERSIZED_REASON: &str = "too large to inline safely.";
const LANGUAGES: [(&str, &str); 11] = [
    ("py", "python"),
    ("js", "javascript"),
    ("ts", "typescript"),
    ("tsx", "tsx"),
    ("jsx", "jsx"),
    ("json", "json"),
    ("md", "markdown"),
    ("sh", "bash"),
    ("yml", "yaml"),
    ("yaml", "yaml"),
    ("toml", "toml"),
];

pub struct Block {
    pub text: String,
    pub tokens: usize,
}

fn language_for(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    LANGUAGES
        .iter()
        .find(|(candidate, _)| *candidate == extension)
        .map(|(_, language)| *language)
        .unwrap_or("")
}

fn slice_lines(text: &str, range: Option<(usize, usize)>) -> String {
    let Some((start, end)) = range else {
        return text.to_string();
    };
    text.lines()
        .skip(start.saturating_sub(1))
        .take(end.saturating_sub(start) + 1)
        .collect::<Vec<_>>()
        .join("\n")
}

fn stub_block(reference: &Reference, path: &Path, reason: &str) -> Block {
    let size = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
    let text = format!(
        "{} ({size} bytes) - {reason} It is available on disk at `{}`.",
        reference.raw,
        path.display()
    );
    Block { text, tokens: 0 }
}

pub fn file_block(
    reference: &Reference,
    cwd: &Path,
    oversize_tokens: usize,
) -> Result<Block, String> {
    let path = resolve_under(cwd, &reference.value)?;
    ensure_allowed(&path)?;
    if !path.exists() {
        return Err("file not found".to_string());
    }
    if !path.is_file() {
        return Err("path is not a file".to_string());
    }
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let sniff = &bytes[..bytes.len().min(BINARY_SNIFF_BYTES)];
    let text = match String::from_utf8(bytes.clone()) {
        Ok(text) if !sniff.contains(&0) => text,
        _ => return Ok(stub_block(reference, &path, BINARY_REASON)),
    };
    let body = slice_lines(&text, reference.line_range)
        .trim_end()
        .to_string();
    let tokens = estimate_tokens(&body);
    if tokens > oversize_tokens {
        return Ok(stub_block(reference, &path, OVERSIZED_REASON));
    }
    let language = language_for(&path);
    let text = format!(
        "{} ({tokens} tokens)\n```{language}\n{body}\n```",
        reference.raw
    );
    Ok(Block { text, tokens })
}

pub fn folder_block(reference: &Reference, cwd: &Path) -> Result<Block, String> {
    let path = resolve_under(cwd, &reference.value)?;
    ensure_allowed(&path)?;
    if !path.exists() {
        return Err("folder not found".to_string());
    }
    if !path.is_dir() {
        return Err("path is not a folder".to_string());
    }
    let canonical_cwd = cwd.canonicalize().unwrap_or_else(|_| cwd.to_path_buf());
    let shown = path
        .strip_prefix(&canonical_cwd)
        .unwrap_or(&path)
        .display()
        .to_string();
    let listing = build_folder_listing(&path, &shown);
    let tokens = estimate_tokens(&listing);
    Ok(Block {
        text: format!("{} ({tokens} tokens)\n{listing}", reference.raw),
        tokens,
    })
}

pub fn text_block(label: &str, content: &str, fence: &str) -> Block {
    let tokens = estimate_tokens(content);
    Block {
        text: format!("{label} ({tokens} tokens)\n```{fence}\n{content}\n```"),
        tokens,
    }
}
