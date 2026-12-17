use serde_json::Value;

pub const ASPECT_RATIOS: [&str; 6] = ["1:1", "16:9", "9:16", "4:3", "3:2", "21:9"];
pub const DEFAULT_MODE: &str = "generate";
pub const DEFAULT_ASPECT_RATIO: &str = "16:9";
const MODES: [&str; 3] = ["generate", "refine", "inspire"];
const MAX_PROMPT_CHARS: usize = 32_000;
const NUL: char = '\0';

#[derive(Debug, Clone, PartialEq)]
pub struct FiboRequest {
    pub mode: String,
    pub prompt: String,
    pub structured_prompt: Option<Value>,
    pub aspect_ratio: String,
    pub seed: Option<u64>,
}

impl FiboRequest {
    pub fn from_action(action: &Value) -> Self {
        Self {
            mode: action["mode"].as_str().unwrap_or(DEFAULT_MODE).to_string(),
            prompt: action["prompt"].as_str().unwrap_or_default().to_string(),
            structured_prompt: action
                .get("structured_prompt")
                .filter(|value| !value.is_null())
                .cloned(),
            aspect_ratio: action["aspect_ratio"]
                .as_str()
                .unwrap_or(DEFAULT_ASPECT_RATIO)
                .trim()
                .to_string(),
            seed: action["seed"].as_u64(),
        }
    }
}

pub fn validate_request(request: &FiboRequest) -> Result<(), String> {
    if !MODES.contains(&request.mode.as_str()) {
        return Err(format!(
            "mode must be one of generate, refine, inspire (got {:?}).",
            request.mode
        ));
    }
    if request.prompt.trim().is_empty() {
        return Err("prompt must not be empty: describe the image or the refinement.".into());
    }
    if request.prompt.chars().count() > MAX_PROMPT_CHARS {
        return Err(format!(
            "prompt is too long (max {MAX_PROMPT_CHARS} characters)."
        ));
    }
    if !ASPECT_RATIOS.contains(&request.aspect_ratio.as_str()) {
        return Err(format!(
            "aspect_ratio must be one of {} (got {:?}).",
            ASPECT_RATIOS.join(", "),
            request.aspect_ratio
        ));
    }
    let fields = [&request.prompt, &request.mode, &request.aspect_ratio];
    if fields.iter().any(|field| field.contains(NUL)) {
        return Err("request fields must not contain null bytes.".into());
    }
    if request
        .structured_prompt
        .as_ref()
        .is_some_and(|value| !value.is_object())
    {
        return Err("structured_prompt must be a JSON object when provided.".into());
    }
    Ok(())
}
