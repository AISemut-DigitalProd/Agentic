use agentic_core::llm::{
    CONNECTION_TEST_TIMEOUT, MODEL_LIST_TIMEOUT, ModelSpec, connection_failure_hint, list_models,
    test_connection, test_tool_calling,
};
use agentic_core::settings::{ModelEntryForm, entry_probe, load_secrets, load_settings};
use agentic_core::ui_text::{
    CONNECTION_TOOLS_MISSING, CONNECTION_TOOLS_WORK, SETTINGS_CONNECTED_MESSAGE,
    SETTINGS_INVALID_FORM_MESSAGE, SETTINGS_TEST_FAILED_MESSAGE, SETTINGS_TEST_HINTED_MESSAGE,
    localize, render as render_text,
};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::parse_entry;
use crate::agent_host::panel_ui::emit;
use crate::state::AppState;

const PROBE_EVENT: &str = "modelProbe";
const REQUEST_FIELD: &str = "request";
const TEST_KIND: &str = "test";
const LIST_KIND: &str = "list";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let kind = match op {
        "modelTest" => TEST_KIND,
        "modelFetch" => LIST_KIND,
        _ => return false,
    };
    let request = payload[REQUEST_FIELD].clone();
    let Some(entry) = parse_entry(payload) else {
        let error = localize(SETTINGS_INVALID_FORM_MESSAGE).to_string();
        emit_probe(
            app,
            json!({ REQUEST_FIELD: request, "kind": kind, "ok": false, "error": error }),
        );
        return true;
    };
    let model = probe_spec(app, &entry);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut body = if kind == TEST_KIND {
            test_body(model).await
        } else {
            list_body(model).await
        };
        body[REQUEST_FIELD] = request;
        body["kind"] = json!(kind);
        emit_probe(&app, body);
    });
    true
}

fn probe_spec(app: &AppHandle, entry: &ModelEntryForm) -> ModelSpec {
    let paths = &app.state::<AppState>().paths;
    entry_probe(entry, &load_settings(paths), &load_secrets(paths))
}

async fn test_body(model: ModelSpec) -> Value {
    match test_connection(model.clone(), CONNECTION_TEST_TIMEOUT).await {
        Ok(name) => {
            let connected = render_text(SETTINGS_CONNECTED_MESSAGE, &[("name", &name)]);
            let tools = tool_calling_text(model).await;
            json!({ "ok": true, "text": format!("{connected}. {tools}") })
        }
        Err(error) => json!({ "ok": false, "error": failure_text(&error) }),
    }
}

async fn tool_calling_text(model: ModelSpec) -> String {
    let works = test_tool_calling(model, CONNECTION_TEST_TIMEOUT)
        .await
        .unwrap_or(false);
    let text = if works {
        CONNECTION_TOOLS_WORK
    } else {
        CONNECTION_TOOLS_MISSING
    };
    localize(text).to_string()
}

async fn list_body(model: ModelSpec) -> Value {
    match list_models(model, MODEL_LIST_TIMEOUT).await {
        Ok(models) => json!({ "ok": true, "models": models }),
        Err(error) => json!({ "ok": false, "error": failure_text(&error) }),
    }
}

fn emit_probe(app: &AppHandle, body: Value) {
    emit(app, PROBE_EVENT, body);
}

fn failure_text(error: &str) -> String {
    match connection_failure_hint(error) {
        Some(hint) => render_text(
            SETTINGS_TEST_HINTED_MESSAGE,
            &[("hint", localize(hint)), ("error", error)],
        ),
        None => render_text(SETTINGS_TEST_FAILED_MESSAGE, &[("error", error)]),
    }
}
