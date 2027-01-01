use std::fmt;

use crate::llm::ModelSpec;
use crate::settings::AgentSettings;

pub const IMAGE_TAG: &str = "image";
const REDACTED: &str = "[REDACTED]";
pub const FREE_IMAGE_LABEL: &str = "Pollinations (free)";
const FREE_IMAGE_BASE_URL: &str = "https://image.pollinations.ai";
const FREE_IMAGE_MODEL: &str = "pollinations-default";
const PREFERRED_MISSING_ERROR: &str =
    "the preferred image provider is not configured or is not tagged \"image\"";

#[derive(Clone, PartialEq)]
pub struct ImageProvider {
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

impl fmt::Debug for ImageProvider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ImageProvider")
            .field("label", &self.label)
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &REDACTED)
            .finish()
    }
}

impl From<&ModelSpec> for ImageProvider {
    fn from(spec: &ModelSpec) -> Self {
        Self {
            label: spec.display_label().to_string(),
            base_url: spec.base_url.clone(),
            model: spec.model.clone(),
            api_key: spec.api_key.clone(),
        }
    }
}

pub fn free_image_provider() -> ImageProvider {
    ImageProvider {
        label: FREE_IMAGE_LABEL.to_string(),
        base_url: FREE_IMAGE_BASE_URL.to_string(),
        model: FREE_IMAGE_MODEL.to_string(),
        api_key: String::new(),
    }
}

impl ImageProvider {
    pub fn is_free(&self) -> bool {
        self.label == FREE_IMAGE_LABEL && self.api_key.is_empty()
    }
}

fn has_image_tag(spec: &ModelSpec) -> bool {
    spec.tags
        .split(|c: char| c == ',' || c.is_whitespace())
        .any(|tag| tag.eq_ignore_ascii_case(IMAGE_TAG))
}

fn is_image_model(spec: &ModelSpec) -> bool {
    spec.is_configured() && has_image_tag(spec)
}

pub fn pick_image_provider(
    settings: &AgentSettings,
    preferred_label: Option<&str>,
) -> Result<ImageProvider, String> {
    let mut candidates = settings.models.iter().filter(|spec| is_image_model(spec));
    match preferred_label.filter(|label| !label.trim().is_empty()) {
        Some(label) => candidates
            .find(|spec| spec.matches_label(label))
            .map(ImageProvider::from)
            .ok_or_else(|| PREFERRED_MISSING_ERROR.to_string()),
        None => Ok(candidates
            .next()
            .map(ImageProvider::from)
            .unwrap_or_else(free_image_provider)),
    }
}
