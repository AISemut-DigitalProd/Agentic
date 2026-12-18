use agentic_core::checkpoint::unix_seconds;
use agentic_core::usage::{REPORT_DAYS, TokenStats, usage_report};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const USAGE_EVENT: &str = "usageRender";

pub fn handle(app: &AppHandle, op: &str) -> bool {
    if op != "usagePage" {
        return false;
    }
    let stats = TokenStats::at(app.state::<AppState>().paths.token_stats_file()).load();
    emit(
        app,
        USAGE_EVENT,
        usage_report(&stats, unix_seconds(), REPORT_DAYS),
    );
    true
}
