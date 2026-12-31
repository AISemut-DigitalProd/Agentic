use agentic_core::agent::{HookSetup, WriteGate};
use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::settings::AgentSettings;
use agentic_core::shell_hooks::load_shell_hooks_with_project;
use agentic_core::write_approval::{PendingStore, WriteGateConfig};
use tauri::{AppHandle, Manager};

use super::HostRuntime;
use super::watch_setup::watch_service;
use crate::state::AppState;

pub(super) fn attach_extras(
    app: &AppHandle,
    settings: &AgentSettings,
    runtime: HostRuntime,
) -> HostRuntime {
    let paths = &app.state::<AppState>().paths;
    let runtime = runtime
        .with_write_gate(WriteGate {
            config: WriteGateConfig::from_settings(settings),
            store: PendingStore::new(&paths.pending_writes_dir()),
        })
        .with_watch(watch_service(app, paths));
    let gate = ProjectGate::resolve(&ProjectTrust::for_paths(paths), &paths.workspace_dir());
    match load_shell_hooks_with_project(paths, gate.hooks_file().as_deref()) {
        Some(hooks) => runtime.with_shell_hooks(HookSetup {
            hooks,
            cwd: paths.workspace_dir(),
        }),
        None => runtime,
    }
}
