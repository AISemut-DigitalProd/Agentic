use std::sync::mpsc::Sender;

use agentic_core::agent::CompletionEvent;
use agentic_core::context::{
    live_context_message, parse_mentions, referenced_list, referenced_tabs,
};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::bridge::{eval, snapshot_text_js};
use crate::state::AppState;
use crate::tabs::tab_label;

pub struct MentionPlan {
    pub task: String,
    pub system_extra: String,
    pub tabs: Vec<(usize, u64)>,
}

pub fn plan_mentions(app: &AppHandle, text: &str) -> MentionPlan {
    let (task, mention) = parse_mentions(text);
    let tabs = app.state::<AppState>().registry().tabs().to_vec();
    let indices = referenced_tabs(&mention, tabs.len());
    let named: Vec<(String, String)> = tabs
        .iter()
        .map(|tab| (tab.title.clone(), tab.url.clone()))
        .collect();
    MentionPlan {
        task,
        system_extra: referenced_list(&indices, &named),
        tabs: indices.iter().map(|&i| (i, tabs[i].id)).collect(),
    }
}

pub fn collect_live_context(
    app: &AppHandle,
    tabs: &[(usize, u64)],
    sender: Sender<CompletionEvent>,
) {
    for &(index, id) in tabs {
        let webview = app.get_webview(&tab_label(id));
        let sender = sender.clone();
        tauri::async_runtime::spawn(async move {
            let message = match webview {
                Some(webview) => snapshot(&webview, index).await,
                None => None,
            };
            let _ = sender.send(CompletionEvent::LiveContext(message));
        });
    }
}

async fn snapshot(webview: &tauri::Webview, index: usize) -> Option<Value> {
    match eval(webview, &snapshot_text_js()).await {
        Ok(Value::String(payload)) => live_context_message(index, &payload),
        _ => None,
    }
}
