use reqwest::Response;
use serde_json::{Value, json};

pub const MAX_HTTP_BODY: usize = 1024 * 1024;
pub const BODY_TOO_LARGE: &str = "MCP response exceeded 1 MiB";
const RAW_PREVIEW_CHARS: usize = 160;
const SSE_DATA_PREFIX: &str = "data:";

pub async fn read_body(mut response: Response) -> Result<String, String> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_HTTP_BODY as u64)
    {
        return Err(BODY_TOO_LARGE.into());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > MAX_HTTP_BODY {
            return Err(BODY_TOO_LARGE.into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

pub fn parse_rpc_text(text: &str, want_id: u64) -> Value {
    if let Ok(value) = serde_json::from_str::<Value>(text) {
        return value;
    }
    let messages: Vec<Value> = text
        .lines()
        .filter_map(|line| line.strip_prefix(SSE_DATA_PREFIX))
        .filter_map(|data| serde_json::from_str::<Value>(data.trim()).ok())
        .collect();
    let matching = messages
        .iter()
        .find(|message| message["id"].as_u64() == Some(want_id));
    match matching.or(messages.first()) {
        Some(message) => message.clone(),
        None => json!({ "raw": text.chars().take(RAW_PREVIEW_CHARS).collect::<String>() }),
    }
}
