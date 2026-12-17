pub mod agent_host;
pub mod artifacts;
pub mod bridge;
pub mod selftest;
pub mod state;
pub mod tabs;
pub mod window;

use agentic_core::settings::AppPaths;
use tauri::{Manager, WindowEvent};

use agent_host::AgentHost;
use agent_host::ops::agent_op;
use state::AppState;
use tabs::commands::{tab_close, tab_list, tab_new, tab_select};
use window::{MAIN_WINDOW, apply_layout, build_main_window};

pub fn run() {
    let self_test = selftest::is_requested();
    let paths = if self_test {
        selftest::scratch_paths()
    } else {
        AppPaths::from_env()
    };
    tauri::Builder::default()
        .manage(AppState::load(paths))
        .manage(AgentHost::default())
        .register_uri_scheme_protocol(artifacts::ARTIFACT_SCHEME, artifacts::serve_artifact)
        .invoke_handler(tauri::generate_handler![
            tab_new, tab_select, tab_close, tab_list, agent_op
        ])
        .setup(move |app| {
            build_main_window(app.handle())?;
            tabs::restore_tabs(app.handle())?;
            if self_test {
                selftest::spawn(app.handle().clone());
            } else {
                agent_host::start(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Resized(_)) && window.label() == MAIN_WINDOW {
                let mode = window.state::<AppState>().panel_mode();
                let _ = apply_layout(window, mode);
            }
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| panic!("failed to run AISemut_Agentic: {error}"));
}
