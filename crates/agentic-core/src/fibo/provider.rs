use std::env;
use std::fmt;

use serde_json::{Value, json};

use super::request::FiboRequest;

const BRIA_ENDPOINT: &str = "https://engine.prod.bria-api.com/v2/image/generate";
const FAL_ENDPOINT: &str = "https://fal.run/fal-ai/bria/fibo/generate";
const REPLICATE_ENDPOINT: &str = "https://api.replicate.com/v1/models/bria/fibo/predictions";
const PROVIDERS: [FiboProvider; 3] = [
    FiboProvider::Bria,
    FiboProvider::Fal,
    FiboProvider::Replicate,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FiboProvider {
    Bria,
    Fal,
    Replicate,
}

impl FiboProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bria => "bria",
            Self::Fal => "fal",
            Self::Replicate => "replicate",
        }
    }

    pub fn env_var(self) -> &'static str {
        match self {
            Self::Bria => "BRIA_API_TOKEN",
            Self::Fal => "FAL_KEY",
            Self::Replicate => "REPLICATE_API_TOKEN",
        }
    }

    pub fn endpoint(self) -> &'static str {
        match self {
            Self::Bria => BRIA_ENDPOINT,
            Self::Fal => FAL_ENDPOINT,
            Self::Replicate => REPLICATE_ENDPOINT,
        }
    }

    pub fn auth_header(self, token: &str) -> (&'static str, String) {
        match self {
            Self::Bria => ("api_token", token.to_string()),
            Self::Fal => ("Authorization", format!("Key {token}")),
            Self::Replicate => ("Authorization", format!("Bearer {token}")),
        }
    }

    pub fn payload(self, structured: &Value, request: &FiboRequest) -> Value {
        let prompt = structured.to_string();
        let ratio = &request.aspect_ratio;
        let mut payload = match self {
            Self::Bria => json!({
                "prompt": prompt, "structured_prompt": structured,
                "aspect_ratio": ratio, "num_results": 1, "sync": true
            }),
            Self::Fal => json!({"prompt": prompt, "aspect_ratio": ratio, "sync_mode": true}),
            Self::Replicate => json!({"input": {"prompt": prompt, "aspect_ratio": ratio}}),
        };
        if let Some(seed) = request.seed {
            let target = match self {
                Self::Replicate => &mut payload["input"],
                _ => &mut payload,
            };
            target["seed"] = seed.into();
        }
        payload
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct FiboAccess {
    pub provider: FiboProvider,
    pub token: String,
    pub endpoint: String,
}

impl fmt::Debug for FiboAccess {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("FiboAccess")
            .field("provider", &self.provider)
            .field("token", &"[REDACTED]")
            .field("endpoint", &self.endpoint)
            .finish()
    }
}

impl FiboAccess {
    pub fn from_env() -> Option<Self> {
        Self::detect(|name| env::var(name).ok())
    }

    pub fn detect(lookup: impl Fn(&str) -> Option<String>) -> Option<Self> {
        PROVIDERS.into_iter().find_map(|provider| {
            let token = lookup(provider.env_var()).filter(|token| !token.trim().is_empty())?;
            Some(Self {
                provider,
                token,
                endpoint: provider.endpoint().to_string(),
            })
        })
    }
}
