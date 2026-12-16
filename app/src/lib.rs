pub mod state;
pub mod tabs;
pub mod window;

use agentic_core::settings::AppPaths;
use tauri::{Manager, WindowEvent};

use state::AppState;
use tabs::commands::{tab_close, tab_list, tab_new, tab_select};
use window::{MAIN_WINDOW, apply_layout, build_main_window};

pub fn run() {
    tauri::Builder::default()
        .manage(AppState::load(AppPaths::from_env()))
        .invoke_handler(tauri::generate_handler![
            tab_new, tab_select, tab_close, tab_list
        ])
        .setup(|app| {
            build_main_window(app.handle())?;
            tabs::restore_tabs(app.handle())?;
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
