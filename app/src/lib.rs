pub mod window;

use tauri::WindowEvent;

use window::layout::PanelMode;
use window::{MAIN_WINDOW, apply_layout, build_main_window};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            build_main_window(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Resized(_)) && window.label() == MAIN_WINDOW {
                let _ = apply_layout(window, PanelMode::Side);
            }
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|error| panic!("failed to run AISemut_Agentic: {error}"));
}
