use std::time::{Duration, Instant};

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::ai_tab::{AI_TAB_TEXT_JS, NO_AI_TAB, ai_tab_observation, is_ai_host};
use agentic_core::approval::host_of_url;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::bridge::eval;
use crate::state::AppState;
use crate::tabs::{pin_agent_tab, tab_label};

const READ_SETTLE: Duration = Duration::from_millis(300);

pub fn read_ai_tab(executor: &PageExecutor) -> ActionOutcome {
    let tabs = executor.app.state::<AppState>().registry().tabs().to_vec();
    let found = tabs
        .iter()
        .map(|tab| (tab.id, host_of_url(&tab.url)))
        .find(|(_, host)| is_ai_host(host));
    let Some((id, host)) = found else {
        return ActionOutcome::Continue {
            observation: NO_AI_TAB.into(),
        };
    };
    let Some(webview) = executor.app.get_webview(&tab_label(id)) else {
        return ActionOutcome::Continue {
            observation: NO_AI_TAB.into(),
        };
    };
    pin_agent_tab(&executor.app, id);
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let transcript = eval(&webview, AI_TAB_TEXT_JS).await.unwrap_or_default();
        let text = transcript.as_str().unwrap_or_default();
        let observation = ai_tab_observation(&host, text);
        if observation.is_ok() {
            emit_log(&app, &format!("◈ read_ai_tab {host}"));
        }
        let message = observation.unwrap_or_else(|waiting| waiting);
        Observation::new(message, Instant::now() + READ_SETTLE)
    });
    ActionOutcome::Async
}
