use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebhookEvent {
    pub route: String,
    pub payload: String,
    pub authorized: bool,
}

pub type WebhookCallback = Arc<dyn Fn(WebhookEvent) + Send + Sync>;

pub async fn start_webhook_listener(
    port: u16,
    secret: String,
    on_event: WebhookCallback,
) -> Result<u16, String> {
    let listener = TcpListener::bind(("127.0.0.1", port))
        .await
        .map_err(|e| format!("Webhook bind failed on 127.0.0.1:{port}: {e}"))?;
    let actual_port = listener.local_addr().map_err(|e| e.to_string())?.port();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let secret_c = secret.clone();
            let cb = Arc::clone(&on_event);
            tokio::spawn(async move {
                let mut buf = vec![0u8; 16 * 1024];
                let Ok(n) = stream.read(&mut buf).await else { return };
                if n == 0 { return; }
                let raw = String::from_utf8_lossy(&buf[..n]);
                let (status, resp_body) = handle_http_webhook(&raw, &secret_c, &cb);
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
                let _ = stream.write_all(resp.as_bytes()).await;
            });
        }
    });
    Ok(actual_port)
}

pub fn handle_http_webhook(raw: &str, expected_secret: &str, on_event: &WebhookCallback) -> (&'static str, String) {
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw, ""));
    let mut lines = head.lines();
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("/");
    if method != "POST" {
        return ("405 Method Not Allowed", json!({ "ok": false, "error": "POST required" }).to_string());
    }
    let route = path.strip_prefix("/webhook/").unwrap_or(path.trim_start_matches('/')).to_string();
    let mut provided = String::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            if kl == "authorization" {
                provided = v.trim().strip_prefix("Bearer ").unwrap_or(v.trim()).to_string();
            } else if kl == "x-webhook-secret" && provided.is_empty() {
                provided = v.trim().to_string();
            }
        }
    }
    let expected = expected_secret.trim();
    let authorized = expected.is_empty() || provided == expected;
    if !authorized {
        return ("401 Unauthorized", json!({ "ok": false, "error": "Invalid webhook secret" }).to_string());
    }
    on_event(WebhookEvent { route: route.clone(), payload: body.trim().to_string(), authorized: true });
    ("200 OK", json!({ "ok": true, "route": route }).to_string())
}
