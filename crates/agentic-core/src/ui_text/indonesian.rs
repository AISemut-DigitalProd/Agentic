mod agent_logs;
mod agent_status;
mod app_actions;
mod app_labels;
mod app_status;
mod automation_logs;
mod consent_logs;
mod labels;
mod tool_logs;

use crate::ui_text::Entry;

pub const TABLES: &[&[Entry]] = &[
    agent_logs::ENTRIES,
    agent_status::ENTRIES,
    app_actions::ENTRIES,
    app_labels::ENTRIES,
    app_status::ENTRIES,
    automation_logs::ENTRIES,
    consent_logs::ENTRIES,
    labels::ENTRIES,
    tool_logs::ENTRIES,
];
