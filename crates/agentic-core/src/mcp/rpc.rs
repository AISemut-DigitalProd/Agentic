use serde_json::{Value, json};

pub const PROTOCOL_VERSION: &str = "2024-11-05";
pub const CLIENT_NAME: &str = "aisemut-agentic";
pub const CLIENT_VERSION: &str = "0.1";
pub const INITIALIZE: &str = "initialize";
pub const INITIALIZED: &str = "notifications/initialized";
pub const METHOD_NOT_FOUND: i64 = -32601;

pub fn request(id: u64, method: &str, params: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

pub fn notification(method: &str) -> Value {
    json!({"jsonrpc": "2.0", "method": method})
}

pub fn initialize_params() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        "capabilities": {"sampling": {}},
        "clientInfo": {"name": CLIENT_NAME, "version": CLIENT_VERSION}
    })
}

pub fn response(id: &Value, outcome: Result<Value, (i64, String)>) -> Value {
    match outcome {
        Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
        Err((code, message)) => {
            json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
        }
    }
}

pub fn into_result(message: Value) -> Result<Value, String> {
    if let Some(error) = message["error"]["message"].as_str() {
        return Err(error.to_string());
    }
    if !message["error"].is_null() {
        return Err(message["error"].to_string());
    }
    Ok(message["result"].clone())
}

pub fn is_server_request(message: &Value) -> bool {
    message["method"].is_string() && !message["id"].is_null()
}
