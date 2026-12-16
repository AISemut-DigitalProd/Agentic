use serde_json::Value;
use tauri::{AppHandle, Webview};

use super::{Report, wait_until_loaded};
use crate::bridge::{CONTEXT_JS, eval};
use crate::tabs::{active_webview, open_tab};

const FIXTURE_URL: &str = "tauri://localhost/selftest/fixture.html";
const COUNT_REFS_JS: &str = "(function(){function c(r){var n=r.querySelectorAll('[data-agentic-ref]').length;r.querySelectorAll('*').forEach(function(e){if(e.shadowRoot)n+=c(e.shadowRoot);});return n;}return c(document);})()";
const REFS_MATCH_JS: &str = "(function(refs){function f(r,ref){var e=r.querySelector('[data-agentic-ref=\"'+ref+'\"]');if(e)return e;var all=r.querySelectorAll('*');for(var i=0;i<all.length;i++){if(all[i].shadowRoot){var s=f(all[i].shadowRoot,ref);if(s)return s;}}return null;}return refs.every(function(ref){return !!f(document,ref);});})";

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("snapshot_setup", Err(error)),
    };
    let raw = match snapshot(&webview).await {
        Ok(raw) => raw,
        Err(error) => return report.record("snapshot_setup", Err(error)),
    };
    let parsed: Value = serde_json::from_str(&raw).unwrap_or(Value::Null);
    let elements = parsed["elements"].as_array().cloned().unwrap_or_default();
    report.record("snapshot_has_refs", refs_present(&webview, &elements).await);
    report.record(
        "snapshot_redacts_password",
        redacts_password(&raw, &elements),
    );
    report.record("snapshot_redacts_tokens", redacts_tokens(&raw));
    report.record(
        "snapshot_reaches_shadow_dom",
        has_label(&elements, "Shadow action"),
    );
    report.record(
        "snapshot_skips_hidden",
        lacks_label(&elements, "Hidden action"),
    );
    report.record(
        "snapshot_counts_canvas",
        check(
            parsed["canvases"].as_array().map(Vec::len) == Some(1),
            "canvas count",
        ),
    );
    report.record(
        "fingerprint_stable",
        fingerprint_stable(&webview, &parsed, elements.len()).await,
    );
}

async fn open_fixture(app: &AppHandle) -> Result<Webview, String> {
    open_tab(app, FIXTURE_URL).map_err(|e| e.to_string())?;
    let webview = active_webview(app).ok_or("fixture tab missing")?;
    wait_until_loaded(&webview, FIXTURE_URL).await?;
    Ok(webview)
}

async fn snapshot(webview: &Webview) -> Result<String, String> {
    let value = eval(webview, CONTEXT_JS).await?;
    value
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("snapshot not a string: {value}"))
}

async fn refs_present(webview: &Webview, elements: &[Value]) -> Result<(), String> {
    let refs: Vec<&str> = elements.iter().filter_map(|e| e["ref"].as_str()).collect();
    let well_formed = refs.len() == elements.len()
        && refs
            .iter()
            .enumerate()
            .all(|(i, r)| *r == format!("e{}", i + 1));
    check(well_formed && !refs.is_empty(), "refs are not e1..eN")?;
    let js = format!(
        "{REFS_MATCH_JS}({})",
        serde_json::to_string(&refs).unwrap_or_default()
    );
    check(
        eval(webview, &js).await == Ok(Value::Bool(true)),
        "DOM refs missing",
    )
}

fn redacts_password(raw: &str, elements: &[Value]) -> Result<(), String> {
    let password = elements
        .iter()
        .find(|e| e["type"] == "password")
        .ok_or("no password item")?;
    check(
        password["label"] == "[REDACTED]",
        "password label not redacted",
    )?;
    check(!raw.contains("hunter2"), "password value leaked")
}

fn redacts_tokens(raw: &str) -> Result<(), String> {
    check(!raw.contains("sk-abcdefghijklmnop1234"), "token leaked")?;
    check(raw.contains("[REDACTED_TOKEN]"), "token marker missing")
}

fn has_label(elements: &[Value], label: &str) -> Result<(), String> {
    check(elements.iter().any(|e| e["label"] == label), label)
}

fn lacks_label(elements: &[Value], label: &str) -> Result<(), String> {
    check(!elements.iter().any(|e| e["label"] == label), label)
}

async fn fingerprint_stable(webview: &Webview, first: &Value, count: usize) -> Result<(), String> {
    let second: Value = serde_json::from_str(&snapshot(webview).await?).unwrap_or(Value::Null);
    check(first["fp"] == second["fp"], "fingerprint changed")?;
    let refs = eval(webview, COUNT_REFS_JS).await?;
    check(
        refs.as_u64() == u64::try_from(count).ok(),
        "stale refs left behind",
    )
}

fn check(condition: bool, detail: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(detail.to_string())
    }
}
