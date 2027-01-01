use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

pub const PLATFORM_KINDS: [&str; 10] = [
    "telegram", "discord", "slack", "whatsapp", "imessage",
    "signal", "matrix", "teams", "email", "webhook",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GatewayChannel {
    pub id: String,
    pub platform: String,
    pub label: String,
    pub enabled: bool,
    pub endpoint: String,
    pub target: String,
    pub token: String,
    pub bot_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GatewayHubConfig {
    pub webhook_port: u16,
    pub webhook_secret: String,
    pub webhook_enabled: bool,
    pub channels: Vec<GatewayChannel>,
}

pub fn load_hub_config(path: &Path) -> GatewayHubConfig {
    let mut cfg: GatewayHubConfig = fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    if cfg.webhook_port == 0 {
        cfg.webhook_port = 8799;
    }
    cfg
}

pub fn save_hub_config(path: &Path, cfg: &GatewayHubConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, bytes).map_err(|e| e.to_string())
}

pub fn validate_platform(platform: &str) -> Result<String, String> {
    let p = platform.trim().to_ascii_lowercase();
    if PLATFORM_KINDS.contains(&p.as_str()) {
        Ok(p)
    } else {
        Err(format!("Unsupported platform '{platform}'. Supported: {}", PLATFORM_KINDS.join(", ")))
    }
}

pub async fn dispatch_channel_message(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    if !ch.enabled {
        return Err(format!("Channel '{}' is disabled.", ch.id));
    }
    match ch.platform.as_str() {
        "imessage" => send_imessage_macos(&ch.target, message),
        "email" => send_email_himalaya_or_hook(ch, message).await,
        "telegram" => send_telegram(ch, message).await,
        "discord" => send_webhook_json(&ch.endpoint, &ch.token, json!({ "content": message })).await,
        "slack" => send_slack(ch, message).await,
        "teams" => send_webhook_json(&ch.endpoint, &ch.token, json!({ "text": message })).await,
        "whatsapp" => send_whatsapp(ch, message).await,
        "signal" => send_signal(ch, message).await,
        "matrix" => send_matrix(ch, message).await,
        "webhook" => send_webhook_json(&ch.endpoint, &ch.token, json!({ "channel": ch.id, "target": ch.target, "message": message })).await,
        other => Err(format!("Unsupported platform: {other}")),
    }
}

fn send_imessage_macos(target: &str, message: &str) -> Result<String, String> {
    if target.trim().is_empty() {
        return Err("iMessage target (phone or Apple ID email) is required.".into());
    }
    let esc_t = target.replace('\\', "\\\\").replace('"', "\\\"");
    let esc_m = message.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "tell application \"Messages\" to send \"{esc_m}\" to participant \"{esc_t}\" of (first account whose service type = iMessage)"
    );
    let out = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("osascript failed: {e}"))?;
    if out.status.success() {
        Ok(format!("Sent iMessage to {target}."))
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

async fn send_email_himalaya_or_hook(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    if !ch.endpoint.trim().is_empty() {
        return send_webhook_json(&ch.endpoint, &ch.token, json!({ "to": ch.target, "subject": ch.label, "body": message })).await;
    }
    let raw = format!("To: {}\nSubject: {}\n\n{}", ch.target, ch.label, message);
    let mut child = Command::new("himalaya")
        .args(["template", "send"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| "Install himalaya CLI or set an email webhook endpoint.".to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let _ = stdin.write_all(raw.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() { Ok(format!("Email sent via himalaya to {}.", ch.target)) } else { Err(String::from_utf8_lossy(&out.stderr).trim().into()) }
}

async fn send_telegram(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", ch.token.trim());
    send_webhook_json(&url, "", json!({ "chat_id": ch.target, "text": message })).await
}

async fn send_slack(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    let url = if ch.endpoint.trim().is_empty() { "https://slack.com/api/chat.postMessage" } else { ch.endpoint.trim() };
    send_webhook_json(url, &ch.token, json!({ "channel": ch.target, "text": message })).await
}

async fn send_whatsapp(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    send_webhook_json(
        &ch.endpoint,
        &ch.token,
        json!({ "messaging_product": "whatsapp", "to": ch.target, "type": "text", "text": { "body": message } }),
    )
    .await
}

async fn send_signal(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    let base = if ch.endpoint.trim().is_empty() { "http://127.0.0.1:8080/v2/send" } else { ch.endpoint.trim() };
    send_webhook_json(base, &ch.token, json!({ "recipients": [ch.target], "message": message })).await
}

async fn send_matrix(ch: &GatewayChannel, message: &str) -> Result<String, String> {
    let url = format!("{}/_matrix/client/v3/rooms/{}/send/m.room.message", ch.endpoint.trim_end_matches('/'), ch.target.trim());
    send_webhook_json(&url, &ch.token, json!({ "msgtype": "m.text", "body": message })).await
}

async fn send_webhook_json(url: &str, bearer: &str, body: serde_json::Value) -> Result<String, String> {
    if url.trim().is_empty() {
        return Err("Endpoint URL is required for this channel.".into());
    }
    let client = reqwest::Client::builder().timeout(Duration::from_secs(15)).build().map_err(|e| e.to_string())?;
    let mut req = client.post(url.trim()).json(&body);
    if !bearer.trim().is_empty() {
        req = req.bearer_auth(bearer.trim());
    }
    let res = req.send().await.map_err(|e| format!("Network error: {e}"))?;
    let code = res.status().as_u16();
    if res.status().is_success() { Ok(format!("Delivered (HTTP {code}).")) } else { Err(format!("Delivery failed (HTTP {code}).")) }
}
