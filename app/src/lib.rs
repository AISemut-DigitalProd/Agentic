pub mod agent_host;
pub mod artifacts;
pub mod bridge;
pub mod browser_backends;
pub mod selftest;
pub mod startup_failure;
pub mod state;
pub mod tabs;
pub mod vpn;
pub mod window;

use agentic_core::diagnostics::{install_crash_hook, set_log_dir};
use agentic_core::profiles::ensure_default_profile;
use agentic_core::settings::{AppPaths, apply_saved_locale, harden_private_dir, load_settings};
use agentic_core::ui_text::init_locale_from_env;
use tauri::{Manager, WindowEvent};

use agent_host::AgentHost;
use agent_host::gateway_state::GatewayHost;
use agent_host::ops::agent_op;
use bridge::recorder::{recorder_start, recorder_stop};
use state::AppState;
use tabs::commands::{
    tab_back, tab_close, tab_forward, tab_home, tab_list, tab_menu, tab_navigate, tab_new,
    tab_reload, tab_rename, tab_select,
};
use window::{MAIN_WINDOW, apply_layout, build_main_window};

pub fn run() {
    let self_test = selftest::is_requested();
    let paths = if self_test {
        selftest::scratch_paths()
    } else {
        AppPaths::from_env()
    };
    if self_test {
        init_locale_from_env();
    } else {
        apply_saved_locale(&load_settings(&paths));
    }
    prepare_private_dirs(&paths);
    let _ = ensure_default_profile(&paths);
    tauri::Builder::default()
        .manage(AppState::load(paths))
        .manage(AgentHost::default())
        .manage(GatewayHost::default())
        .register_uri_scheme_protocol(artifacts::ARTIFACT_SCHEME, artifacts::serve_artifact)
        .invoke_handler(tauri::generate_handler![
            tab_new,
            tab_select,
            tab_close,
            tab_rename,
            tab_navigate,
            tab_back,
            tab_forward,
            tab_reload,
            tab_home,
            tab_list,
            tab_menu,
            agent_op,
            recorder_start,
            recorder_stop
        ])
        .setup(move |app| {
            build_main_window(app.handle())?;
            tabs::open_start_tab(app.handle())?;
            if self_test {
                selftest::spawn(app.handle().clone());
            } else {
                let cfg = load_settings(&app.state::<AppState>().paths);
                let _ = vpn::apply_settings(app.handle(), &cfg);
                agent_host::start(app.handle());
                agent_host::ops_extras::bot_daemon::spawn(app.handle().clone());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::CloseRequested { .. }) && window.label() == MAIN_WINDOW {
                agent_host::ops_extras::ops_ide_terminal::kill_all_sessions();
            }
            if matches!(
                event,
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }
            ) && window.label() == MAIN_WINDOW
            {
                let mode = window.state::<AppState>().panel_mode();
                let _ = apply_layout(window, mode);
            }
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|error| startup_failure::report_and_exit(&error))
        .run(|_app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                agent_host::ops_extras::ops_ide_terminal::kill_all_sessions();
            }
        });
}

fn prepare_private_dirs(paths: &AppPaths) {
    harden_private_dir(&paths.data_dir);
    harden_private_dir(&paths.config_dir);
    set_log_dir(&paths.data_dir);
    install_crash_hook();
}
