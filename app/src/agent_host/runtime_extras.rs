use agentic_core::settings::AgentSettings;
use tauri::AppHandle;

use super::HostRuntime;

pub(super) fn attach_extras(
    _app: &AppHandle,
    _settings: &AgentSettings,
    runtime: HostRuntime,
) -> HostRuntime {
    runtime
}
