use std::sync::{Mutex, MutexGuard, PoisonError};

use agentic_core::gateway::service::ServiceHandle;
use agentic_core::gateway::telegram::bot_token;
use agentic_core::settings::{load_secrets, load_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

pub const GATEWAY_STATUS_EVENT: &str = "gatewayStatus";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GatewayConfig {
    pub token: String,
    pub allowlist: Vec<i64>,
}

pub struct RunningGateway {
    pub config: GatewayConfig,
    pub handle: ServiceHandle,
}

#[derive(Default)]
pub struct GatewayState {
    pub running: Option<RunningGateway>,
    pub generation: u64,
    pub ready: bool,
    pub error: Option<String>,
    pub bot: Option<String>,
}

#[derive(Default)]
pub struct GatewayHost {
    state: Mutex<GatewayState>,
}

impl GatewayHost {
    pub fn lock(&self) -> MutexGuard<'_, GatewayState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub fn record_report(app: &AppHandle, generation: u64, error: Option<&str>) {
    {
        let host = app.state::<GatewayHost>();
        let mut state = host.lock();
        if state.generation != generation {
            return;
        }
        state.ready = error.is_none();
        state.error = error.map(str::to_string);
    }
    emit_status(app);
}

pub fn record_bot(app: &AppHandle, bot: &str) {
    app.state::<GatewayHost>().lock().bot = Some(bot.to_string());
    emit_status(app);
}

pub fn emit_status(app: &AppHandle) {
    emit(app, GATEWAY_STATUS_EVENT, status_payload(app));
}

fn status_payload(app: &AppHandle) -> Value {
    let paths = &app.state::<AppState>().paths;
    let settings = load_settings(paths);
    let has_token = bot_token(&load_secrets(paths)).is_some();
    let host = app.state::<GatewayHost>();
    let state = host.lock();
    json!({
        "ok": true,
        "enabled": settings.gateway_enabled,
        "hasToken": has_token,
        "allowlist": settings.gateway_allowed_chats,
        "running": state.running.is_some(),
        "connected": state.ready,
        "error": state.error,
        "bot": state.bot,
    })
}
