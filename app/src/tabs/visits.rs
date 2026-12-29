use std::sync::{LazyLock, Mutex};

use agentic_core::memory::{
    EmbeddingConfig, MemoryStore, VisitHistory, index_visited_page, is_indexable_url,
};
use agentic_core::settings::{AppPaths, load_secrets, load_settings};
use serde::Deserialize;
use serde_json::Value;
use tauri::{AppHandle, Manager, Webview};

use crate::bridge::{eval, snapshot_text_js};
use crate::state::AppState;

static HISTORY_WRITES: Mutex<()> = Mutex::new(());
static INDEX_HTTP: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

#[derive(Deserialize)]
struct PageSnapshot {
    url: String,
    title: String,
    text: String,
}

pub fn note_visit(webview: &Webview, url: &str, title: &str, loaded: bool) {
    let app = webview.app_handle();
    let history = memory_store(app).visit_history();
    let (url, title) = (url.to_string(), title.to_string());
    tauri::async_runtime::spawn_blocking(move || write_visit(&history, &url, &title, loaded));
    if loaded {
        let webview = webview.clone();
        tauri::async_runtime::spawn(async move { index_page(&webview).await });
    }
}

fn write_visit(history: &VisitHistory, url: &str, title: &str, loaded: bool) {
    let Ok(_guard) = HISTORY_WRITES.lock() else {
        return;
    };
    let written = if loaded {
        history.record(url, title)
    } else {
        history.retitle(url, title)
    };
    written.ok();
}

async fn index_page(webview: &Webview) {
    let Ok(Value::String(payload)) = eval(webview, &snapshot_text_js()).await else {
        return;
    };
    let Ok(page) = serde_json::from_str::<PageSnapshot>(&payload) else {
        return;
    };
    if !is_indexable_url(&page.url) {
        return;
    }
    let app = webview.app_handle();
    let paths = app.state::<AppState>().paths.clone();
    let Ok(config) = tauri::async_runtime::spawn_blocking(move || embedding_config(&paths)).await
    else {
        return;
    };
    let index = memory_store(app).page_index();
    index_visited_page(
        &index,
        &INDEX_HTTP,
        config.as_ref(),
        &page.url,
        &page.title,
        &page.text,
    )
    .await
    .ok();
}

fn embedding_config(paths: &AppPaths) -> Option<EmbeddingConfig> {
    EmbeddingConfig::from_settings(&load_settings(paths), &load_secrets(paths))
}

fn memory_store(app: &AppHandle) -> MemoryStore {
    MemoryStore::at(app.state::<AppState>().paths.memory_dir())
}
