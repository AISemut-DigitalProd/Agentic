pub mod agent_host;
pub mod artifacts;
pub mod bridge;
pub mod pet;
pub mod selftest;
pub mod startup_failure;
pub mod state;
pub mod tabs;
pub mod window;

use agentic_core::diagnostics::{install_crash_hook, set_log_dir};
use agentic_core::profiles::ensure_default_profile;
use agentic_core::settings::{AppPaths, harden_private_dir};
use agentic_core::ui_text::init_locale_from_env;
use tauri::{Manager, WindowEvent};

use agent_host::AgentHost;
use agent_host::ops::agent_op;
use bridge::recorder::{recorder_start, recorder_stop};
use pet::PetHost;
use pet::ask::pet_ask;
use pet::commands::{
    pet_action, pet_can_interrupt, pet_drag_begin, pet_drag_end, pet_drag_move, pet_hide,
    pet_preference, pet_ready, pet_rename, pet_resize,
};
use state::AppState;
use tabs::commands::{tab_close, tab_list, tab_menu, tab_new, tab_select};
use window::{MAIN_WINDOW, apply_layout, build_main_window};

pub fn run() {
    init_locale_from_env();
    let self_test = selftest::is_requested();
    let paths = if self_test {
        selftest::scratch_paths()
    } else {
        AppPaths::from_env()
    };
    prepare_private_dirs(&paths);
    let _ = ensure_default_profile(&paths);
    let pet_host = PetHost::load(&paths);
    tauri::Builder::default()
        .manage(AppState::load(paths))
        .manage(AgentHost::default())
        .manage(pet_host)
        .register_uri_scheme_protocol(artifacts::ARTIFACT_SCHEME, artifacts::serve_artifact)
        .invoke_handler(tauri::generate_handler![
            tab_new,
            tab_select,
            tab_close,
            tab_list,
            tab_menu,
            agent_op,
            recorder_start,
            recorder_stop,
            pet_ready,
            pet_resize,
            pet_drag_begin,
            pet_drag_move,
            pet_drag_end,
            pet_action,
            pet_preference,
            pet_hide,
            pet_can_interrupt,
            pet_rename,
            pet_ask
        ])
        .setup(move |app| {
            build_main_window(app.handle())?;
            tabs::restore_tabs(app.handle())?;
            if self_test {
                selftest::spawn(app.handle().clone());
            } else {
                agent_host::start(app.handle());
                pet::start(app.handle());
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
        .unwrap_or_else(|error| startup_failure::report_and_exit(&error));
}

fn prepare_private_dirs(paths: &AppPaths) {
    harden_private_dir(&paths.data_dir);
    harden_private_dir(&paths.config_dir);
    set_log_dir(&paths.data_dir);
    install_crash_hook();
}
