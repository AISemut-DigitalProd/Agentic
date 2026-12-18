use std::sync::PoisonError;
use std::time::Instant;

use agentic_core::agent::{STREAM_FLUSH_INTERVAL, TICK_INTERVAL};
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::hydrate::{send_hydrate, send_hydrate_if_changed};
use super::page_events::deliver_page_events;
use super::panel_ui::emit_stream;
use super::thread_ops::persist_when_stopped;

pub fn spawn(app: AppHandle) {
    let tick_app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(TICK_INTERVAL);
        loop {
            interval.tick().await;
            tick(&tick_app);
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
    if let Some(runtime) = app.state::<AgentHost>().runtime().as_mut() {
        runtime.tick(Instant::now());
        deliver_page_events(app, runtime);
    }
    if persist_when_stopped(app) {
        send_hydrate(app);
    } else {
        send_hydrate_if_changed(app);
    }
}

fn flush(app: &AppHandle) {
    let host = app.state::<AgentHost>();
    let Some(sink) = host.stream.get() else {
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
