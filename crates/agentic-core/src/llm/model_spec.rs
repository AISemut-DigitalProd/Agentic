use std::fmt;

use serde::{Deserialize, Serialize};

const FIELD_SEPARATOR: char = '|';
const MIN_REQUIRED_FIELDS: usize = 3;
const API_KEY_FIELD: usize = 3;
const CONTEXT_FIELD: usize = 4;
const VISION_FIELD: usize = 5;
const TAGS_FIELD: usize = 6;
const VISION_TRUE_VALUES: [&str; 4] = ["1", "true", "yes", "vision"];
const REDACTED: &str = "[REDACTED]";
const FREE_TIER_SUFFIX: &str = ":free";
const FREE_TIER_ROUTER: &str = "openrouter/free";

const GEMINI_CONTEXT: u32 = 1_000_000;
const CLAUDE_CONTEXT: u32 = 200_000;
const LARGE_CONTEXT: u32 = 128_000;
const DEFAULT_CONTEXT: u32 = 32_000;
const LARGE_CONTEXT_MARKERS: [&str; 9] = [
    "gpt-4o", "gpt-4.1", "gpt-5", "o3", "o4", "deepseek", "qwen", "llama", "mistral",
];
const VISION_MARKERS: [&str; 9] = [
    "gpt-4o", "gpt-4.1", "gpt-5", "claude", "gemini", "vision", "-vl", "llava", "pixtral",
];

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ModelSpec {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub context_tokens: u32,
    pub vision: bool,
    pub tags: String,
}

impl fmt::Debug for ModelSpec {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ModelSpec")
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .field("context_tokens", &self.context_tokens)
            .field("vision", &self.vision)
            .field("tags", &self.tags)
            .finish()
    }
}

impl ModelSpec {
    pub fn parse_line(line: &str) -> Option<Self> {
        let parts: Vec<&str> = line.split(FIELD_SEPARATOR).map(str::trim).collect();
        let required_present = parts.len() >= MIN_REQUIRED_FIELDS
            && parts[..MIN_REQUIRED_FIELDS].iter().all(|p| !p.is_empty());
        if !required_present {
            return None;
        }
        let field = |index: usize| parts.get(index).copied().unwrap_or("");
        Some(Self {
            label: parts[0].to_string(),
            base_url: parts[1].trim_end_matches('/').to_string(),
            model: parts[2].to_string(),
            api_key: field(API_KEY_FIELD).to_string(),
            context_tokens: field(CONTEXT_FIELD).parse().unwrap_or(0),
            vision: VISION_TRUE_VALUES.contains(&field(VISION_FIELD).to_ascii_lowercase().as_str()),
            tags: field(TAGS_FIELD).to_string(),
        })
    }

    pub fn effective_context(&self) -> u32 {
        if self.context_tokens > 0 {
            return self.context_tokens;
        }
        let model = self.model.to_ascii_lowercase();
        if model.contains("gemini") {
            return GEMINI_CONTEXT;
        }
        if model.contains("claude") {
            return CLAUDE_CONTEXT;
        }
        if LARGE_CONTEXT_MARKERS.iter().any(|m| model.contains(m)) {
            return LARGE_CONTEXT;
        }
        DEFAULT_CONTEXT
    }

    pub fn effective_vision(&self) -> bool {
        let model = self.model.to_ascii_lowercase();
        self.vision || VISION_MARKERS.iter().any(|m| model.contains(m))
    }

    pub fn display_label(&self) -> &str {
        let label = self.label.trim();
        if label.is_empty() {
            self.model.trim()
        } else {
            label
        }
    }

    pub fn matches_label(&self, label: &str) -> bool {
        let label = label.trim();
        !label.is_empty() && self.display_label() == label
    }

    pub fn is_free_tier(&self) -> bool {
        let model = self.model.trim().to_ascii_lowercase();
        model == FREE_TIER_ROUTER || model.ends_with(FREE_TIER_SUFFIX)
    }

    pub fn is_configured(&self) -> bool {
        !self.base_url.trim().is_empty()
    }

    pub fn key(&self) -> String {
        format!("{}|{}", self.base_url.trim_end_matches('/'), self.model)
    }
}
