use std::sync::{Arc, Mutex, PoisonError};

use agentic_core::mcp::SamplingPort;
use agentic_core::threads::first_exchange;
use agentic_core::title::{TitleFuture, TitlePort, TitleSource, upgrade_title};
use serde_json::json;
use tauri::{AppHandle, Manager};

use super::AgentHost;
use super::hydrate::send_hydrate;
use super::thread_ops::thread_store;

const USER_ROLE: &str = "user";

#[derive(Default)]
struct TitleSampler(Mutex<Option<Arc<dyn SamplingPort>>>);

struct SamplingTitles(Arc<dyn SamplingPort>);

impl TitlePort for SamplingTitles {
    fn generate(&self, prompt: String, _max_tokens: u32) -> TitleFuture {
        self.0
            .sample(vec![json!({"role": USER_ROLE, "content": prompt})])
    }
}

pub fn install_title_sampler(app: &AppHandle, sampler: Arc<dyn SamplingPort>) {
    if app.try_state::<TitleSampler>().is_none() {
        app.manage(TitleSampler::default());
    }
    let state = app.state::<TitleSampler>();
    *state.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(sampler);
}

fn installed_sampler(app: &AppHandle) -> Option<Arc<dyn SamplingPort>> {
    let state = app.try_state::<TitleSampler>()?;
    state
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

pub fn upgrade_active_title(app: &AppHandle) {
    let Some(sampler) = installed_sampler(app) else {
        return;
    };
    let Some(id) = app.state::<AgentHost>().session().active_thread() else {
        return;
    };
    let Some(thread) = thread_store(app).load(&id) else {
        return;
    };
    let mut state = thread.title_state();
    if !state.awaits_upgrade() {
        return;
    }
    let Some((opener, reply)) = first_exchange(&thread.messages) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let port = SamplingTitles(sampler);
        if !upgrade_title(&mut state, &port, &opener, &reply).await {
            return;
        }
        let title = state.title().unwrap_or_default();
        if thread_store(&app)
            .offer_title(&id, title, TitleSource::Llm)
            .unwrap_or(false)
        {
            send_hydrate(&app);
        }
    });
}

pub fn rename_thread(app: &AppHandle, id: &str, title: &str) {
    thread_store(app).rename(id, title).ok();
}
