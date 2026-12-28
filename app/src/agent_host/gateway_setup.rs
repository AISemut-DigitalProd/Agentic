use std::sync::Arc;

use agentic_core::gateway::ChatAllowlist;
use agentic_core::gateway::service::{POLL_RETRY_DELAY, ServiceParts, StatusReport, spawn_service};
use agentic_core::gateway::telegram::{ReqwestTransport, TelegramPlatform, bot_token};
use agentic_core::settings::{load_secrets, load_settings};
use tauri::{AppHandle, Manager};

use super::gateway_driver::HostDriver;
use super::gateway_state::{
    GatewayConfig, GatewayHost, RunningGateway, emit_status, record_report,
};
use super::voice::SettingsTranscriber;
use crate::state::AppState;

pub fn restart(app: &AppHandle) {
    let desired = desired_config(app);
    {
        let host = app.state::<GatewayHost>();
        let mut state = host.lock();
        if state.running.as_ref().map(|running| &running.config) == desired.as_ref() {
            return;
        }
        if let Some(old) = state.running.take() {
            old.handle.stop();
        }
        state.generation += 1;
        state.ready = false;
        state.error = None;
        let generation = state.generation;
        state.running = desired.map(|config| start(app, generation, config));
    }
    emit_status(app);
}

pub fn telegram_platform(app: &AppHandle, token: String) -> TelegramPlatform<ReqwestTransport> {
    let transport = ReqwestTransport::new(
        token,
        tauri::async_runtime::handle().inner().clone(),
        app.state::<AppState>().paths.gateway_inbox_dir(),
    );
    TelegramPlatform::new(transport)
}

fn desired_config(app: &AppHandle) -> Option<GatewayConfig> {
    let paths = &app.state::<AppState>().paths;
    let settings = load_settings(paths);
    if !settings.gateway_enabled {
        return None;
    }
    let token = bot_token(&load_secrets(paths))?;
    Some(GatewayConfig {
        token,
        allowlist: settings.gateway_allowed_chats,
    })
}

fn start(app: &AppHandle, generation: u64, config: GatewayConfig) -> RunningGateway {
    let report_app = app.clone();
    let report: StatusReport = Arc::new(move |error| record_report(&report_app, generation, error));
    let handle = spawn_service(ServiceParts {
        platform: telegram_platform(app, config.token.clone()),
        allowlist: ChatAllowlist::new(config.allowlist.clone()),
        transcriber: Arc::new(SettingsTranscriber::new(
            app.state::<AppState>().paths.clone(),
        )),
        driver: Arc::new(HostDriver::new(app.clone())),
        report,
        retry_delay: POLL_RETRY_DELAY,
    });
    RunningGateway { config, handle }
}
