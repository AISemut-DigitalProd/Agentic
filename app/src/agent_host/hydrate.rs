use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::automation_setup::app_estop;
use super::panel_ui::emit_hydrate;
use super::thread_ops::{recent_prompts, thread_summaries};
use crate::state::AppState;

const IDLE_STATUS: &str = "Ready";
const FIRST_CYCLE: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lists {
    Include,
    Skip,
}

fn current_payload(app: &AppHandle, lists: Lists) -> Value {
    let host = app.state::<AgentHost>();
    let runtime_payload = host.runtime().as_ref().map(|rt| rt.hydrate_payload());
    let mut payload = runtime_payload.unwrap_or_else(|| idle_payload(app));
    merge_session_fields(app, &mut payload, lists);
    payload
}

fn merge_session_fields(app: &AppHandle, payload: &mut Value, lists: Lists) {
    let host = app.state::<AgentHost>();
    let (logs, active_thread, force_reset, tokens) = {
        let mut session = host.session();
        (
            session.logs(),
            session.active_thread(),
            session.take_force_reset(),
            session.tokens(),
        )
    };
    let Some(fields) = payload.as_object_mut() else {
        return;
    };
    fields.insert("logs".into(), json!(logs));
    fields.insert("activeThreadId".into(), json!(active_thread));
    fields.insert("forceReset".into(), json!(force_reset));
    fields.insert("sessionTokens".into(), json!(tokens));
    fields.insert(
        "parental".into(),
        app.state::<AppState>().parental.summary_json(),
    );
    let paths = &app.state::<AppState>().paths;
    let settings = agentic_core::settings::load_settings(paths);
    let locale = agentic_core::settings::saved_locale(&settings).code();
    let layout = match app.state::<AppState>().panel_mode() {
        crate::window::layout::PanelMode::Full => "full",
        crate::window::layout::PanelMode::Split => "split",
        crate::window::layout::PanelMode::Side => "side",
        crate::window::layout::PanelMode::Ide => "ide",
    };
    fields.insert("theme".into(), json!(settings.agent_theme));
    fields.insert("locale".into(), json!(locale));
    fields.insert("layout".into(), json!(layout));
    if lists == Lists::Include {
        fields.insert("recentPrompts".into(), json!(recent_prompts(app)));
        fields.insert("threads".into(), json!(thread_summaries(app)));
    }
}

pub fn send_hydrate(app: &AppHandle) {
    let payload = current_payload(app, Lists::Include);
    remember(app, &payload);
    emit_hydrate(app, &payload);
    use tauri::Emitter;
    if let Some(theme) = payload["theme"].as_str() {
        let _ = app.emit_to(
            crate::window::TAB_STRIP_LABEL,
            "themeChanged",
            json!({ "theme": theme }),
        );
    }
    if let Some(locale) = payload["locale"].as_str() {
        let _ = app.emit_to(
            crate::window::TAB_STRIP_LABEL,
            "localeChanged",
            json!({ "locale": locale }),
        );
    }
    if let Some(layout) = payload["layout"].as_str() {
        let _ = app.emit_to(
            crate::window::TAB_STRIP_LABEL,
            "layoutChanged",
            json!({ "mode": layout }),
        );
    }
}

pub fn send_hydrate_if_changed(app: &AppHandle) {
    let payload = current_payload(app, Lists::Skip);
    if remember(app, &payload) {
        emit_hydrate(app, &payload);
    }
}

fn remember(app: &AppHandle, payload: &Value) -> bool {
    let host = app.state::<AgentHost>();
    let mut last = host
        .last_hydrate
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *last == *payload {
        return false;
    }
    *last = payload.clone();
    true
}

fn idle_payload(app: &AppHandle) -> Value {
    json!({
        "status": IDLE_STATUS,
        "running": false,
        "paused": false,
        "question": Value::Null,
        "milestones": [],
        "cycle": FIRST_CYCLE,
        "pending": Value::Null,
        "estop": app_estop(&app.state::<AppState>().paths).is_engaged(),
    })
}
