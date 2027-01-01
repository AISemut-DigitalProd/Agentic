use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

const CALL_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Deserialize)]
pub struct SlancarBridge {
    pub url: String,
    pub port: u16,
    pub token: String,
    pub pid: u32,
    pub version: String,
}

pub fn bridge_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("Slancar")
        .join("mcp-bridge.json")
}

pub fn load_bridge() -> Result<SlancarBridge, String> {
    let path = bridge_path();
    let raw = std::fs::read_to_string(&path)
        .map_err(|_| "Slancar MCP bridge not found. Launch Slancar Browser and enable MCP Bridge.".to_string())?;
    serde_json::from_str(&raw).map_err(|e| format!("Invalid Slancar mcp-bridge.json: {e}"))
}

pub async fn call_tool(tool: &str, args: Value) -> Result<String, String> {
    let bridge = load_bridge()?;
    let client = reqwest::Client::builder()
        .timeout(CALL_TIMEOUT)
        .build()
        .map_err(|e| e.to_string())?;
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": args }
    });
    let resp = client
        .post(&bridge.url)
        .bearer_auth(&bridge.token)
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .send()
        .await
        .map_err(|e| format!("Slancar MCP unreachable ({}): {}", bridge.url, e.without_url()))?;
    let status = resp.status().as_u16();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("Slancar MCP HTTP {status}: {text}"));
    }
    let parsed: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    if let Some(err) = parsed.get("error") {
        let msg = err["message"].as_str().unwrap_or("Slancar MCP tool error");
        return Err(msg.to_string());
    }
    extract_content(&parsed["result"])
}

fn extract_content(result: &Value) -> Result<String, String> {
    let is_err = result["isError"].as_bool().unwrap_or(false);
    let mut parts = Vec::new();
    if let Some(arr) = result["content"].as_array() {
        for item in arr {
            if let Some(t) = item["text"].as_str() {
                parts.push(t.to_string());
            } else if item["type"] == "image" {
                parts.push("[screenshot captured via Slancar MCP]".to_string());
            }
        }
    }
    let joined = if parts.is_empty() {
        result.to_string()
    } else {
        parts.join("\n")
    };
    if is_err { Err(joined) } else { Ok(joined) }
}

pub async fn eval_js(script: &str) -> Result<Value, String> {
    let out = call_tool("browser_eval_js", json!({ "code": script })).await?;
    Ok(Value::String(out))
}

pub async fn probe() -> Value {
    let Ok(bridge) = load_bridge() else {
        return json!({ "available": false, "status": "Not detected (Slancar not running)" });
    };
    match call_tool("browser_status", json!({})).await {
        Ok(info) => json!({
            "available": true,
            "url": bridge.url,
            "port": bridge.port,
            "version": bridge.version,
            "status": format!("Connected · Slancar v{} (port {})", bridge.version, bridge.port),
            "detail": info,
        }),
        Err(err) => json!({
            "available": false,
            "url": bridge.url,
            "port": bridge.port,
            "status": format!("Bridge file found (port {}), but unreachable: {err}", bridge.port),
        }),
    }
}

pub async fn execute_action(name: &str, action: &Value, js_fallback: Option<String>) -> Result<String, String> {
    if let Some(code) = js_fallback {
        return call_tool("browser_eval_js", json!({ "code": code })).await;
    }
    match name {
        "navigate" => call_tool("browser_navigate", json!({ "url": action["url"] })).await,
        "back" => call_tool("browser_back", json!({})).await,
        "list_tabs" => call_tool("browser_list_tabs", json!({})).await,
        "open_tab" => call_tool("browser_open_tab", json!({ "url": action["url"].as_str().unwrap_or("about:blank") })).await,
        "switch_tab" => call_tool("browser_switch_tab", json!({ "index": action["index"].as_u64().unwrap_or(1) })).await,
        "close_tab" => call_tool("browser_close_tab", json!({ "index": action["index"].as_u64().unwrap_or(1) })).await,
        "inspect_page" => call_tool("browser_extract", json!({})).await,
        "screenshot" | "inspect_visual" | "vision_analyze" => call_tool("browser_screenshot", json!({})).await,
        "browser_diagnostics" => call_tool("browser_status", json!({})).await,
        other => Err(format!("Slancar MCP backend does not directly implement '{other}'.")),
    }
}
