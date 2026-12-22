use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::limits::MAX_REQUEST_LINE_BYTES;

pub const LINE_TOO_LONG: &str = "request line too long";
pub const MALFORMED_LINE: &str = "malformed request line";

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct RpcRequest {
    pub id: u64,
    pub tool: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct RpcResponse {
    pub id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ok: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RpcResponse {
    pub fn success(id: u64, value: Value) -> Self {
        Self {
            id,
            ok: Some(value),
            error: None,
        }
    }

    pub fn failure(id: u64, message: impl Into<String>) -> Self {
        Self {
            id,
            ok: None,
            error: Some(message.into()),
        }
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

pub fn parse_request(line: &str) -> Result<RpcRequest, &'static str> {
    if line.len() > MAX_REQUEST_LINE_BYTES {
        return Err(LINE_TOO_LONG);
    }
    serde_json::from_str(line.trim()).map_err(|_| MALFORMED_LINE)
}
