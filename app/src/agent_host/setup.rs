use std::sync::mpsc::channel;

use agentic_core::agent::TICK_INTERVAL;
use agentic_core::llm::{CONNECT_TIMEOUT, NO_MODELS_ERROR, configured_models, resolve_models};
use agentic_core::settings::load_settings;
use tauri::async_runtime::JoinHandle;
use tauri::{AppHandle, Manager};

use super::cli_models::selectable_models;
use super::gateway_setup::restart as restart_gateway;
use super::models::{BuildInputs, build_runtime};
use super::{AgentHost, InstallOutcome, PreparedRuntime};
use crate::state::AppState;

pub const SETUP_SUPERSEDED: &str = "Pengaturan yang lebih baru sedang dimuat.";

pub fn spawn_setup(app: AppHandle) -> JoinHandle<Result<(), String>> {
    restart_gateway(&app);
    let generation = app.state::<AgentHost>().begin_setup();
    tauri::async_runtime::spawn(async move {
        let outcome = run_setup(&app, generation).await;
        if let Err(error) = &outcome {
            app.state::<AgentHost>()
                .fail_setup(generation, error.clone());
        }
        outcome
    })
}

async fn run_setup(app: &AppHandle, generation: u64) -> Result<(), String> {
    let settings = load_settings(&app.state::<AppState>().paths);
    let configured = configured_models(selectable_models(&settings)).map_err(str::to_string)?;
    let http = reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .build()
        .unwrap_or_default();
    let mut models = resolve_models(&http, configured).await;
    if models.is_empty() {
        return Err(NO_MODELS_ERROR.to_string());
    }
    let services = app.state::<AgentHost>();
    let paths = app.state::<AppState>().paths.clone();
    services
        .llm_services()
        .prepare_models(&paths, &mut models)
        .await;
    let policy = services.llm_services().policy_for(&settings, &models);
    let (completions, receiver) = channel();
    let runtime = build_runtime(
        app,
        &settings,
        BuildInputs {
            http,
            models,
            policy,
        },
        completions.clone(),
        receiver,
    );
    install_when_idle(
        app,
        generation,
        PreparedRuntime {
            runtime,
            completions,
        },
    )
    .await
}

async fn install_when_idle(
    app: &AppHandle,
    generation: u64,
    prepared: PreparedRuntime,
) -> Result<(), String> {
    let mut pending = prepared;
    loop {
        match app.state::<AgentHost>().install(generation, pending) {
            InstallOutcome::Installed => return Ok(()),
            InstallOutcome::Superseded => return Err(SETUP_SUPERSEDED.to_string()),
            InstallOutcome::Busy(prepared) => pending = *prepared,
        }
        tokio::time::sleep(TICK_INTERVAL).await;
    }
}
