use agentic_core::memory::USER_CHAR_BUDGET;
use agentic_core::memory::profile::ProfileLifecycle;
use serde_json::{Value, json};
use tauri::AppHandle;

use super::panel_ui::emit;
use super::profile_session::lifecycle;

const LIST_OP: &str = "userProfileList";
const DELETE_OP: &str = "userProfileDelete";
const CLEAR_OP: &str = "userProfileClear";
const LEARNING_OP: &str = "userProfileLearning";
const TIDY_OP: &str = "userProfileTidy";
const PROFILE_EVENT: &str = "userProfile";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    let lifecycle = lifecycle(app);
    let outcome = match op {
        LIST_OP => Ok(()),
        DELETE_OP => delete_entry(&lifecycle, payload),
        CLEAR_OP => lifecycle.profile().delete_all(),
        LEARNING_OP => lifecycle
            .consent()
            .set(payload["enabled"].as_bool().unwrap_or(false)),
        TIDY_OP => lifecycle.tidy_now(),
        _ => return false,
    };
    emit(app, PROFILE_EVENT, listing(&lifecycle, outcome));
    true
}

fn delete_entry(lifecycle: &ProfileLifecycle, payload: &Value) -> Result<(), String> {
    let Some(index) = payload["index"].as_u64() else {
        return Ok(());
    };
    lifecycle.profile().delete(index as usize).map(|_| ())
}

fn listing(lifecycle: &ProfileLifecycle, outcome: Result<(), String>) -> Value {
    let entries: Vec<Value> = lifecycle
        .profile()
        .entries()
        .into_iter()
        .map(|entry| json!({"index": entry.index, "text": entry.text}))
        .collect();
    json!({
        "ok": outcome.is_ok(),
        "error": outcome.err(),
        "entries": entries,
        "learning": lifecycle.consent().is_granted(),
        "chars": lifecycle.profile().char_count(),
        "budget": USER_CHAR_BUDGET,
        "tidyDue": lifecycle.tidy_is_due(),
        "sessionsSinceTidy": lifecycle.sessions_since_tidy(),
    })
}
