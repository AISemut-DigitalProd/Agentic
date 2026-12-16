use agentic_core::agent::MilestoneStatus;
use serde_json::{Value, json};
use tauri::AppHandle;

use super::action_cases::check;
use super::scripted_run::{run_script, tool_reply};
use super::{Report, wait_until_loaded};
use crate::tabs::{active_webview, open_tab};

const FORM_URL: &str = "tauri://localhost/selftest/form.html";
const THANKS: &str = "Terima kasih, data tersimpan";
const GRANTED_LOG: &str = "✔ Permission granted for this action.";
const GATED_ACTIONS: usize = 4;

pub async fn run(app: &AppHandle, report: &mut Report) {
    report.record(
        "c10_form_plan_type_submit_assert_done",
        form_flow(app).await,
    );
}

fn script() -> Vec<(&'static str, Value)> {
    vec![
        (
            "plan",
            json!({"milestones": ["Isi form", "Kirim dan verifikasi"], "success": THANKS}),
        ),
        ("type", json!({"selector": "#name", "text": "Semut"})),
        (
            "type",
            json!({"selector": "#email", "text": "semut@example.com"}),
        ),
        ("type", json!({"selector": "#city", "text": "Bandung"})),
        ("milestone_update", json!({"index": 0, "status": "done"})),
        ("click", json!({"selector": "#submit"})),
        ("wait_selector", json!({"text": THANKS, "ms": 3000})),
        ("assert", json!({"text": THANKS})),
        (
            "done",
            json!({"summary": "Form terkirim dan terverifikasi"}),
        ),
    ]
}

async fn form_flow(app: &AppHandle) -> Result<(), String> {
    open_tab(app, FORM_URL).map_err(|e| e.to_string())?;
    let webview = active_webview(app).ok_or("form tab missing")?;
    wait_until_loaded(&webview, FORM_URL).await?;
    let replies = script()
        .into_iter()
        .enumerate()
        .map(|(i, (name, arguments))| tool_reply(i, name, arguments))
        .collect();
    let (runtime, ui) = run_script(app, replies).await;
    let state = &runtime.state;
    let asserted = format!("assert(“{THANKS}”) = true");
    let has_assert = state
        .messages
        .iter()
        .any(|m| m["content"] == asserted.as_str());
    check(has_assert, &format!("assert missing, log {:?}", ui.lines()))?;
    check(state.verified, "run not verified")?;
    let granted = ui.lines().iter().filter(|l| *l == GRANTED_LOG).count();
    check(granted == GATED_ACTIONS, &format!("approvals {granted}"))?;
    let all_done = state
        .milestones
        .iter()
        .all(|m| m.status == MilestoneStatus::Done);
    check(
        all_done && state.milestones.len() == 2,
        "milestones not done",
    )?;
    check(
        state.status_text == "Done",
        &format!("status {:?}", state.status_text),
    )
}
