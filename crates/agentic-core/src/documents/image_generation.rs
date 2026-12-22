use super::image_provider::{ImageProvider, pick_image_provider};
use crate::settings::AgentSettings;

const MAX_IMAGE_COUNT: u32 = 4;
const DEFAULT_IMAGE_COUNT: u32 = 1;
const EMPTY_PROMPT_ERROR: &str = "the image prompt is empty";
const COUNT_ERROR: &str = "the image count must be between 1 and 4";
const NO_IMAGES_ERROR: &str = "the image provider returned no images";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRequest {
    pub prompt: String,
    pub size: Option<String>,
    pub count: u32,
}

impl ImageRequest {
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            size: None,
            count: DEFAULT_IMAGE_COUNT,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageResponse {
    pub images: Vec<Vec<u8>>,
}

pub trait ImageGenerator: Send + Sync {
    fn generate(
        &self,
        provider: &ImageProvider,
        request: &ImageRequest,
    ) -> Result<ImageResponse, String>;
}

fn validate(request: &ImageRequest) -> Result<(), String> {
    if request.prompt.trim().is_empty() {
        return Err(EMPTY_PROMPT_ERROR.to_string());
    }
    if request.count == 0 || request.count > MAX_IMAGE_COUNT {
        return Err(COUNT_ERROR.to_string());
    }
    Ok(())
}

pub fn generate_image(
    settings: &AgentSettings,
    preferred_label: Option<&str>,
    generator: &dyn ImageGenerator,
    request: &ImageRequest,
) -> Result<ImageResponse, String> {
    validate(request)?;
    let provider = pick_image_provider(settings, preferred_label)?;
    let response = generator.generate(&provider, request)?;
    if response.images.is_empty() {
        return Err(NO_IMAGES_ERROR.to_string());
    }
    Ok(response)
}
