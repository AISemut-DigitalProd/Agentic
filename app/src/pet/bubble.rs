use agentic_core::pet::{Expression, format_agent_bubble};
use tauri::{AppHandle, Emitter, Manager};

use super::clock::now_secs;
use super::host::PetHost;
use super::interrupt::allows_interrupt;
use super::window::PET_LABEL;

const SPEAK_EVENT: &str = "petSpeak";
const NO_TAB_HIDDEN: bool = false;

pub fn announce(app: &AppHandle, line: &str) {
    let Some(bubble) = format_agent_bubble(line) else {
        return;
    };
    if app.get_webview_window(PET_LABEL).is_none() {
        return;
    }
    if track_and_check(app, bubble.expression) {
        let _ = app.emit_to(PET_LABEL, SPEAK_EVENT, bubble);
    }
}

fn track_and_check(app: &AppHandle, expression: Expression) -> bool {
    let coding_now = expression == Expression::Coding;
    let host = app.state::<PetHost>();
    let mut runtime = host.lock();
    let still_coding = runtime.agent_coding && coding_now;
    runtime.agent_coding = still_coding;
    let interrupt = allows_interrupt(&runtime, now_secs(), NO_TAB_HIDDEN);
    runtime.agent_coding = coding_now;
    interrupt
}
