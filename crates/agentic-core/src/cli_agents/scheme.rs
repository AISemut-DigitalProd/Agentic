use super::meta::CliAgentMeta;
use crate::llm::ModelSpec;

pub const CLI_SCHEME: &str = "cli://";
const CLI_TAG: &str = "cli";

pub fn cli_base_url(id: &str) -> String {
    format!("{CLI_SCHEME}{}", id.trim().to_lowercase())
}

pub fn is_cli_base_url(base_url: &str) -> bool {
    base_url
        .trim()
        .get(..CLI_SCHEME.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(CLI_SCHEME))
}

pub fn cli_id_from_base_url(base_url: &str) -> Option<&str> {
    let trimmed = base_url.trim();
    if !is_cli_base_url(trimmed) {
        return None;
    }
    let id = trimmed[CLI_SCHEME.len()..].trim_matches('/');
    (!id.is_empty()).then_some(id)
}

pub fn to_model_spec(agent: &CliAgentMeta) -> ModelSpec {
    ModelSpec {
        label: agent.model_label.to_string(),
        base_url: cli_base_url(agent.id),
        model: agent.id.to_string(),
        api_key: String::new(),
        context_tokens: 0,
        vision: false,
        tags: CLI_TAG.to_string(),
    }
}
