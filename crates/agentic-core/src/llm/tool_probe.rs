use std::time::Duration;

use serde_json::{Value, json};

use super::connection_test::probe_chat;
use super::model_spec::ModelSpec;
use crate::ui_text::CONNECTION_TIMEOUT_ERROR;

pub const PROBE_TOOL_NAME: &str = "report_status";
const PROBE_PROMPT: &str =
    "Call the report_status tool with status set to ok. Do not answer in text.";

pub fn probe_tool() -> Value {
    json!({
        "type": "function",
        "function": {
            "name": PROBE_TOOL_NAME,
            "description": "Report a status word.",
            "parameters": {
                "type": "object",
                "properties": {"status": {"type": "string"}},
                "required": ["status"]
            }
        }
    })
}

pub async fn test_tool_calling(model: ModelSpec, timeout: Duration) -> Result<bool, String> {
    tokio::time::timeout(timeout, request_tool_call(model))
        .await
        .unwrap_or_else(|_| Err(CONNECTION_TIMEOUT_ERROR.to_string()))
}

async fn request_tool_call(model: ModelSpec) -> Result<bool, String> {
    let messages = vec![json!({"role": "user", "content": PROBE_PROMPT})];
    let reply = probe_chat(model, messages, vec![probe_tool()]).await?;
    Ok(reply
        .tool_calls
        .iter()
        .any(|call| call.name == PROBE_TOOL_NAME))
}
