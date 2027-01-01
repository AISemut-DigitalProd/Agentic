use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Provider {
    pub id: &'static str,
    pub label: &'static str,
    pub base_url: &'static str,
    pub needs_key: bool,
}

const fn hosted(id: &'static str, label: &'static str, base_url: &'static str) -> Provider {
    Provider {
        id,
        label,
        base_url,
        needs_key: true,
    }
}

const fn local(id: &'static str, label: &'static str, base_url: &'static str) -> Provider {
    Provider {
        id,
        label,
        base_url,
        needs_key: false,
    }
}

pub const PROVIDERS: &[Provider] = &[
    hosted("9router", "9Router (yanto.top)", "https://9router.yanto.top/v1"),
    hosted("openai", "OpenAI", "https://api.openai.com/v1"),
    hosted("openrouter", "OpenRouter", "https://openrouter.ai/api/v1"),
    hosted("groq", "Groq", "https://api.groq.com/openai/v1"),
    hosted("deepseek", "DeepSeek", "https://api.deepseek.com/v1"),
    hosted("mistral", "Mistral", "https://api.mistral.ai/v1"),
    hosted("xai", "xAI (Grok)", "https://api.x.ai/v1"),
    hosted("together", "Together AI", "https://api.together.xyz/v1"),
    hosted(
        "fireworks",
        "Fireworks",
        "https://api.fireworks.ai/inference/v1",
    ),
    hosted(
        "gemini",
        "Google Gemini (OpenAI-compat)",
        "https://generativelanguage.googleapis.com/v1beta/openai",
    ),
    local("ollama", "Ollama (local)", "http://127.0.0.1:11434/v1"),
    local("lmstudio", "LM Studio (local)", "http://127.0.0.1:1234/v1"),
    hosted("custom", "Custom", ""),
];
