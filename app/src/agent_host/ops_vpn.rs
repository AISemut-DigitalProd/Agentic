use agentic_core::settings::{load_settings, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit;
use crate::state::AppState;
use crate::vpn;

const RENDER_EVENT: &str = "vpnRender";
const TEST_EVENT: &str = "vpnTestResult";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "vpnPage" => {
            let settings = load_settings(&app.state::<AppState>().paths);
            emit(app, RENDER_EVENT, vpn::status_json(&settings));
        }
        "vpnSave" => save(app, payload),
        "vpnTest" => test(app),
        _ => return false,
    }
    true
}

fn save(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    if let Some(v) = payload["mode"].as_str() {
        settings.vpn_mode = v.trim().to_string();
    }
    if let Some(v) = payload["dohProvider"].as_str() {
        settings.vpn_doh_provider = v.trim().to_string();
    }
    if let Some(v) = payload["proxyScheme"].as_str() {
        settings.vpn_proxy_scheme = v.trim().to_string();
    }
    if let Some(v) = payload["proxyHost"].as_str() {
        settings.vpn_proxy_host = v.trim().to_string();
    }
    if let Some(v) = payload["proxyPort"].as_u64() {
        settings.vpn_proxy_port = u16::try_from(v).unwrap_or(1080);
    }
    if let Some(v) = payload["bypassDomains"].as_str() {
        settings.vpn_bypass_domains = v.trim().to_string();
    }
    if let Some(v) = payload["adShield"].as_bool() {
        settings.privacy_ad_shield = v;
    }
    let _ = save_settings(paths, &settings);
    let outcome = vpn::apply_settings(app, &settings);
    let mut view = vpn::status_json(&settings);
    match outcome {
        Ok(msg) => {
            view["ok"] = json!(true);
            view["notice"] = json!(msg);
        }
        Err(err) => {
            view["ok"] = json!(false);
            view["error"] = json!(err);
        }
    }
    emit(app, RENDER_EVENT, view);
}

fn test(app: &AppHandle) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let res = tokio::task::spawn_blocking(move || vpn::test_tunnel(&settings))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        let body = match res {
            Ok(msg) => json!({ "ok": true, "text": msg }),
            Err(err) => json!({ "ok": false, "text": err }),
        };
        emit(&app, TEST_EVENT, body);
    });
}
