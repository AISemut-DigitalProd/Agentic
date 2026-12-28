use std::sync::PoisonError;
use std::time::Instant;

use agentic_core::agent::{STREAM_FLUSH_INTERVAL, TICK_INTERVAL};
use agentic_core::diagnostics::log_ai_error;
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::hydrate::{send_hydrate, send_hydrate_if_changed};
use super::page_events::deliver_page_events;
use super::panel_ui::emit_stream;
use super::parental_tick;
use super::side_questions::deliver_finished;
use super::stop_request::honor_stop_request;
use super::thread_ops::{persist_first_message, persist_when_stopped};

const TICK_STAGE: &str = "ticker.tick";

pub fn spawn(app: AppHandle) {
    let tick_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(TICK_INTERVAL);
        loop {
            interval.tick().await;
            let app = tick_app.clone();
            if let Err(error) = tokio::task::spawn_blocking(move || tick(&app)).await {
                log_ai_error(TICK_STAGE, &error.to_string());
            }
        }
    });
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(STREAM_FLUSH_INTERVAL);
        loop {
            interval.tick().await;
            flush(&app);
        }
    });
}

fn tick(app: &AppHandle) {
    parental_tick::run(app);
    deliver_finished(app);
    let host = app.state::<AgentHost>();
    if let Some(runtime) = host.runtime().as_mut() {
        honor_stop_request(&host, runtime);
        runtime.tick(Instant::now());
        deliver_page_events(app, runtime);
    }
    persist_first_message(app);
    if persist_when_stopped(app) {
        send_hydrate(app);
    } else {
        send_hydrate_if_changed(app);
    }
}

fn flush(app: &AppHandle) {
    let Some(sink) = app.state::<AgentHost>().stream_sink() else {
        return;
    };
    let update = sink
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take_if_dirty();
    if let Some((think, content)) = update {
        emit_stream(app, &think, &content);
    }
}
