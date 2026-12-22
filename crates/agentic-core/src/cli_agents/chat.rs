use serde_json::Value;

use super::exec::execute_cli;
use super::idle::{CLI_IDLE_TIMEOUT, IdleHooks};
use super::prompt::format_prompt;
use super::scheme::cli_id_from_base_url;
use crate::llm::{ChatReply, Chunk, ErrorKind, LlmError, ModelSpec};

const CHARS_PER_TOKEN: usize = 4;

fn estimate_tokens(text: &str) -> u64 {
    let tokens = text.chars().count() / CHARS_PER_TOKEN;
    u64::try_from(tokens).unwrap_or(u64::MAX).max(1)
}

pub fn run_cli_chat(
    spec: &ModelSpec,
    messages: &[Value],
    on_chunk: &mut dyn FnMut(Chunk),
) -> Result<ChatReply, LlmError> {
    let id = cli_id_from_base_url(&spec.base_url)
        .unwrap_or(spec.model.as_str())
        .to_string();
    if id.trim().is_empty() {
        let message = format!("Unknown CLI agent: {}", spec.base_url);
        return Err(LlmError::new(message, ErrorKind::PermanentModel));
    }
    let prompt = format_prompt(messages);
    let mut on_wait = |_| {};
    let mut hooks = IdleHooks {
        on_chunk,
        on_wait: &mut on_wait,
    };
    let content = execute_cli(&id, &prompt, CLI_IDLE_TIMEOUT, &mut hooks)?;
    Ok(ChatReply {
        input_tokens: estimate_tokens(&prompt),
        output_tokens: estimate_tokens(&content),
        content,
        model: spec.label.clone(),
        used_native_tools: false,
        ..ChatReply::default()
    })
}
