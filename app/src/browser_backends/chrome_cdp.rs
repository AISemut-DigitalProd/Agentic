use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use super::ws_client::LocalWs;

const HTTP_TIMEOUT: Duration = Duration::from_secs(6);
const CHROME_MAC_BIN: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CdpTarget {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub web_socket_debugger_url: String,
}

pub async fn list_pages(base_url: &str) -> Result<Vec<CdpTarget>, String> {
    let base = base_url.trim().trim_end_matches('/');
    let client = reqwest::Client::builder().timeout(HTTP_TIMEOUT).build().map_err(|e| e.to_string())?;
    let resp = client.get(format!("{base}/json/list")).send().await
        .map_err(|e| format!("Chrome CDP unreachable at {base}: {}", e.without_url()))?;
    let body = resp.text().await.map_err(|e| e.to_string())?;
    let all: Vec<CdpTarget> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(all.into_iter().filter(|t| t.kind == "page" && !t.web_socket_debugger_url.is_empty()).collect())
}

pub async fn cdp_command(ws_url: &str, method: &str, params: Value) -> Result<Value, String> {
    let ws_url = ws_url.to_string();
    let method = method.to_string();
    tokio::task::spawn_blocking(move || {
        let mut ws = LocalWs::connect(&ws_url)?;
        let req = json!({ "id": 1, "method": method, "params": params });
        ws.send_text(&req.to_string())?;
        for _ in 0..40 {
            let text = ws.read_text()?;
            let msg: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            if msg["id"].as_u64() == Some(1) {
                if let Some(err) = msg.get("error") {
                    return Err(err["message"].as_str().unwrap_or("CDP error").to_string());
                }
                return Ok(msg["result"].clone());
            }
        }
        Err("Timed out waiting for CDP response.".into())
    })
    .await
    .map_err(|e| e.to_string())?
}

async fn active_page(base_url: &str) -> Result<CdpTarget, String> {
    list_pages(base_url)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| "No active page tab found in Chrome CDP.".to_string())
}

pub async fn eval_js(base_url: &str, script: &str) -> Result<Value, String> {
    let page = active_page(base_url).await?;
    let res = cdp_command(
        &page.web_socket_debugger_url,
        "Runtime.evaluate",
        json!({ "expression": script, "returnByValue": true, "awaitPromise": true }),
    )
    .await?;
    if let Some(exc) = res.get("exceptionDetails") {
        let text = exc["exception"]["description"]
            .as_str()
            .or_else(|| exc["text"].as_str())
            .unwrap_or("JS exception");
        return Err(text.to_string());
    }
    let val = res["result"]["value"].clone();
    match val {
        Value::String(s) => Ok(Value::String(s)),
        Value::Null => Ok(Value::String(String::new())),
        other => Ok(Value::String(other.to_string())),
    }
}

pub async fn probe(base_url: &str) -> Value {
    match list_pages(base_url).await {
        Ok(pages) => json!({
            "available": true,
            "url": base_url,
            "tabs": pages.len(),
            "status": format!("Connected · Chrome CDP ({} page tab(s))", pages.len()),
            "pages": pages.iter().take(8).map(|p| json!({"title": p.title, "url": p.url})).collect::<Vec<_>>(),
        }),
        Err(err) => json!({
            "available": false,
            "url": base_url,
            "tabs": 0,
            "status": err,
        }),
    }
}

pub fn launch_chrome(port: u16, profile_dir: &Path) -> Result<String, String> {
    if !Path::new(CHROME_MAC_BIN).is_file() {
        return Err("Google Chrome not found at /Applications/Google Chrome.app.".into());
    }
    let _ = std::fs::create_dir_all(profile_dir);
    Command::new(CHROME_MAC_BIN)
        .args([
            &format!("--remote-debugging-port={port}"),
            &format!("--user-data-dir={}", profile_dir.display()),
            "--no-first-run",
            "--no-default-browser-check",
            "about:blank",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to launch Chrome: {e}"))?;
    Ok(format!("Launched Google Chrome with CDP on http://127.0.0.1:{port}"))
}

pub async fn execute_action(
    base_url: &str,
    name: &str,
    action: &Value,
    js_fallback: Option<String>,
) -> Result<String, String> {
    if let Some(code) = js_fallback {
        let val = eval_js(base_url, &code).await?;
        return Ok(val.as_str().unwrap_or("ok").to_string());
    }
    let base = base_url.trim().trim_end_matches('/');
    match name {
        "list_tabs" => {
            let pages = list_pages(base).await?;
            let lines: Vec<String> = pages
                .iter()
                .enumerate()
                .map(|(i, p)| format!("{}. {} — {}", i + 1, p.title, p.url))
                .collect();
            Ok(if lines.is_empty() { "No Chrome tabs open.".into() } else { lines.join("\n") })
        }
        "navigate" => {
            let url = action["url"].as_str().unwrap_or_default();
            let page = active_page(base).await?;
            cdp_command(&page.web_socket_debugger_url, "Page.navigate", json!({ "url": url })).await?;
            Ok(format!("Navigated Chrome tab to {url}"))
        }
        "open_tab" => {
            let url = action["url"].as_str().unwrap_or("about:blank");
            let page = active_page(base).await?;
            cdp_command(&page.web_socket_debugger_url, "Target.createTarget", json!({ "url": url })).await?;
            Ok(format!("Opened Chrome tab: {url}"))
        }
        "switch_tab" => {
            let idx = action["index"].as_u64().unwrap_or(1).saturating_sub(1) as usize;
            let pages = list_pages(base).await?;
            let target = pages.get(idx).ok_or("Tab index out of range.")?;
            cdp_command(&target.web_socket_debugger_url, "Page.bringToFront", json!({})).await?;
            Ok(format!("Switched to Chrome tab #{}: {}", idx + 1, target.title))
        }
        "close_tab" => {
            let idx = action["index"].as_u64().unwrap_or(1).saturating_sub(1) as usize;
            let pages = list_pages(base).await?;
            let target = pages.get(idx).ok_or("Tab index out of range.")?;
            let client = reqwest::Client::new();
            let _ = client.get(format!("{base}/json/close/{}", target.id)).send().await;
            Ok(format!("Closed Chrome tab #{}", idx + 1))
        }
        "back" => {
            eval_js(base, "history.back(); 'ok'").await?;
            Ok("Navigated back in Chrome.".into())
        }
        "inspect_page" => {
            let val = eval_js(base, "JSON.stringify({title:document.title,url:location.href,text:(document.body?.innerText||'').slice(0,4000)})").await?;
            Ok(val.as_str().unwrap_or("").to_string())
        }
        "screenshot" | "inspect_visual" | "vision_analyze" => {
            let page = active_page(base).await?;
            let res = cdp_command(&page.web_socket_debugger_url, "Page.captureScreenshot", json!({ "format": "jpeg", "quality": 70 })).await?;
            let bytes = res["data"].as_str().map_or(0, str::len);
            Ok(format!("Captured Chrome CDP screenshot ({bytes} base64 chars) on {}", page.url))
        }
        other => Err(format!("Chrome CDP backend does not directly implement '{other}'.")),
    }
}
