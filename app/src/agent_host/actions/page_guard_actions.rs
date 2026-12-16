use std::path::{Path, PathBuf};
use std::time::Instant;

use agentic_core::agent::{ActionOutcome, upload_page_allowed};
use serde_json::Value;
use tauri::{Manager, Url};

use super::active_page;
use super::upload_prompt::{UploadRequest, ask_upload};
use crate::agent_host::PageExecutor;
use crate::state::AppState;

const SELECT_EXISTING: &str = "Select an existing local file for a secure HTTPS page.";
const CONFIRM_ACCEPTED: &str = "Next confirm on this page will be accepted.";
const CONFIRM_CANCELLED: &str = "Next confirm on this page will be cancelled.";
const NO_AGENT_PAGE: &str = "There is no active agent page.";

pub fn upload_file(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let Some((path, url)) = prepare_upload(executor, action["path"].as_str().unwrap_or_default())
    else {
        return ActionOutcome::Continue {
            observation: SELECT_EXISTING.into(),
        };
    };
    let request = UploadRequest {
        app: executor.app.clone(),
        completions: executor.completions.clone(),
        path,
        url,
    };
    let app = executor.app.clone();
    if app.run_on_main_thread(move || ask_upload(request)).is_err() {
        return ActionOutcome::Continue {
            observation: SELECT_EXISTING.into(),
        };
    }
    ActionOutcome::Async
}

fn prepare_upload(executor: &PageExecutor, raw_path: &str) -> Option<(PathBuf, Url)> {
    let path = Path::new(raw_path)
        .canonicalize()
        .ok()
        .filter(|path| path.is_file())?;
    let url = active_page(executor)?.url().ok()?;
    upload_page_allowed(url.as_str()).then_some((path, url))
}

pub fn handle_dialog(executor: &PageExecutor, action: &Value) -> ActionOutcome {
    let accept = action["accept"].as_bool().unwrap_or(false);
    let observation = if active_page(executor).is_none() {
        NO_AGENT_PAGE
    } else {
        let state = executor.app.state::<AppState>();
        state.guards().queue_confirm(accept, Instant::now());
        if accept {
            CONFIRM_ACCEPTED
        } else {
            CONFIRM_CANCELLED
        }
    };
    ActionOutcome::Continue {
        observation: observation.into(),
    }
}
