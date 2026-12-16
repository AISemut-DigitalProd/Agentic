use std::time::Instant;

use agentic_core::agent::{ActionOutcome, Observation};
use agentic_core::net::FetchPolicy;
use agentic_core::skills::SkillLibrary;
use serde_json::Value;
use tauri::Manager;

use super::completion::send_when_ready;
use crate::agent_host::PageExecutor;
use crate::agent_host::panel_ui::emit_log;
use crate::state::AppState;

pub fn install_skill(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let paths = &executor.app.state::<AppState>().paths;
    let library = SkillLibrary::new(paths.skills_dir(), paths.skill_ledger_file());
    let action = action.clone();
    let app = executor.app.clone();
    send_when_ready(executor.completions.clone(), async move {
        let report = library
            .install_action(&action, &FetchPolicy::public())
            .await;
        emit_log(&app, &report.log);
        Observation::new(report.observation, Instant::now())
    });
    ActionOutcome::Async
}
