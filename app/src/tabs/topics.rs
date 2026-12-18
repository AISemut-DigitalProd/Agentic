use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agentic_core::mcp::SamplingPort;
use agentic_core::tabs::{TopicLabels, clean_topic, groupable_host, topic_messages};
use tauri::{AppHandle, Manager};

use super::{NEW_TAB_TITLE, tabs_changed};

const MAX_TOPIC_ENTRIES: usize = 256;

#[derive(Default)]
pub struct TopicLabeler {
    sampler: Mutex<Option<Arc<dyn SamplingPort>>>,
    labels: Mutex<TopicLabels>,
    pending: Mutex<HashSet<String>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn install_topic_labeler(app: &AppHandle, sampler: Arc<dyn SamplingPort>) {
    if app.try_state::<TopicLabeler>().is_none() {
        app.manage(TopicLabeler::default());
    }
    *lock(&app.state::<TopicLabeler>().sampler) = Some(sampler);
}

pub fn topic_labels(app: &AppHandle) -> TopicLabels {
    app.try_state::<TopicLabeler>()
        .map(|labeler| lock(&labeler.labels).clone())
        .unwrap_or_default()
}

pub fn request_topic(app: &AppHandle, url: &str, title: &str) {
    let Some(labeler) = app.try_state::<TopicLabeler>() else {
        return;
    };
    let Some(sampler) = lock(&labeler.sampler).clone() else {
        return;
    };
    let Some(host) = groupable_host(url) else {
        return;
    };
    if title.trim().is_empty() || title == NEW_TAB_TITLE || lock(&labeler.labels).contains_key(url)
    {
        return;
    }
    if !lock(&labeler.pending).insert(url.to_string()) {
        return;
    }
    let messages = topic_messages(title, &host);
    let app = app.clone();
    let url = url.to_string();
    tauri::async_runtime::spawn(async move {
        let label = sampler
            .sample(messages)
            .await
            .ok()
            .as_deref()
            .and_then(clean_topic);
        store_topic(&app, url, label);
    });
}

fn store_topic(app: &AppHandle, url: String, label: Option<String>) {
    let labeler = app.state::<TopicLabeler>();
    lock(&labeler.pending).remove(&url);
    let Some(label) = label else {
        return;
    };
    {
        let mut labels = lock(&labeler.labels);
        if labels.len() >= MAX_TOPIC_ENTRIES {
            labels.clear();
        }
        labels.insert(url, label);
    }
    let _ = tabs_changed(app);
}
