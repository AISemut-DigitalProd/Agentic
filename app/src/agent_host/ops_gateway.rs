use std::thread;

use agentic_core::gateway::telegram::{TELEGRAM_TOKEN_KEY, bot_token};
use agentic_core::settings::{load_secrets, load_settings, save_secrets, save_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::gateway_setup::{restart, telegram_platform};
use super::gateway_state::{emit_status, record_bot};
use super::panel_ui::emit;
use crate::state::AppState;

const STATUS_OP: &str = "gatewayStatus";
const SAVE_OP: &str = "gatewaySave";
const TEST_OP: &str = "gatewayTest";
const RESULT_EVENT: &str = "gatewayResult";
const SAVE_RESULT: &str = "save";
const TEST_RESULT: &str = "test";
const NO_TOKEN_ERROR: &str = "Isi token bot Telegram terlebih dahulu.";
const TEST_THREAD: &str = "gateway-test";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        STATUS_OP => emit_status(app),
        SAVE_OP => save(app, payload),
        TEST_OP => test(app, payload),
        _ => return false,
    }
    true
}

fn save(app: &AppHandle, payload: &Value) {
    let outcome = apply_save(app, payload);
    let saved = outcome.is_ok();
    if saved {
        restart(app);
    }
    emit_result(app, SAVE_RESULT, outcome.map(|()| None));
    if saved {
        emit_status(app);
    }
}

fn apply_save(app: &AppHandle, payload: &Value) -> Result<(), String> {
    let paths = &app.state::<AppState>().paths;
    let mut secrets = load_secrets(paths);
    if payload["clearToken"].as_bool() == Some(true) {
        secrets.set(TELEGRAM_TOKEN_KEY.into(), String::new());
    }
    let token = payload["token"].as_str().map(str::trim).unwrap_or_default();
    if !token.is_empty() {
        secrets.set(TELEGRAM_TOKEN_KEY.into(), token.to_string());
    }
    let enabled = payload["enabled"].as_bool().unwrap_or_default();
    if enabled && bot_token(&secrets).is_none() {
        return Err(NO_TOKEN_ERROR.into());
    }
    save_secrets(paths, &secrets).map_err(|error| error.to_string())?;
    let mut settings = load_settings(paths);
    settings.gateway_enabled = enabled;
    settings.gateway_allowed_chats = parse_allowlist(&payload["allowlist"]);
    save_settings(paths, &settings).map_err(|error| error.to_string())
}

fn test(app: &AppHandle, payload: &Value) {
    let supplied = payload["token"].as_str().map(str::trim).unwrap_or_default();
    let token = if supplied.is_empty() {
        bot_token(&load_secrets(&app.state::<AppState>().paths))
    } else {
        Some(supplied.to_string())
    };
    let Some(token) = token else {
        emit_result(app, TEST_RESULT, Err(NO_TOKEN_ERROR.into()));
        return;
    };
    let app = app.clone();
    let spawned = thread::Builder::new().name(TEST_THREAD.into()).spawn({
        let app = app.clone();
        move || run_test(&app, token)
    });
    if let Err(error) = spawned {
        emit_result(&app, TEST_RESULT, Err(error.to_string()));
    }
}

fn run_test(app: &AppHandle, token: String) {
    let outcome = telegram_platform(app, token)
        .bot_username()
        .map_err(|error| error.0);
    if let Ok(bot) = &outcome {
        record_bot(app, bot);
    }
    emit_result(app, TEST_RESULT, outcome.map(Some));
}

fn emit_result(app: &AppHandle, op: &str, outcome: Result<Option<String>, String>) {
    let payload = match outcome {
        Ok(bot) => json!({"op": op, "ok": true, "bot": bot}),
        Err(error) => json!({"op": op, "ok": false, "error": error}),
    };
    emit(app, RESULT_EVENT, payload);
}

fn parse_allowlist(value: &Value) -> Vec<i64> {
    let mut chats: Vec<i64> = match value {
        Value::Array(items) => items.iter().filter_map(chat_id_of).collect(),
        Value::String(text) => text
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter_map(|part| part.parse().ok())
            .collect(),
        _ => Vec::new(),
    };
    chats.sort_unstable();
    chats.dedup();
    chats
}

fn chat_id_of(item: &Value) -> Option<i64> {
    item.as_i64()
        .or_else(|| item.as_str().and_then(|text| text.trim().parse().ok()))
}
