pub mod layout;

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, Webview, WebviewBuilder, WebviewUrl,
    Window,
};

use crate::state::AppState;

use layout::{PanelMode, Rect, ShellLayout, compute_layout};

pub const MAIN_WINDOW: &str = "main";
pub const TAB_STRIP_LABEL: &str = "tabstrip";
pub const AGENT_LABEL: &str = "agent";
pub const TAB_LABEL_PREFIX: &str = "tab-";
const WINDOW_TITLE: &str = "AISemut_Agentic";
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 820.0;
const TAB_STRIP_PAGE: &str = "tabs.html";
const AGENT_PAGE: &str = "agent.html";

pub fn build_main_window(app: &AppHandle) -> tauri::Result<Window> {
    let window = tauri::window::WindowBuilder::new(app, MAIN_WINDOW)
        .title(WINDOW_TITLE)
        .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .build()?;
    let layout = current_layout(&window, app.state::<AppState>().panel_mode())?;
    add_shell_child(&window, TAB_STRIP_LABEL, TAB_STRIP_PAGE, layout.tab_strip)?;
    add_shell_child(&window, AGENT_LABEL, AGENT_PAGE, layout.panel)?;
    Ok(window)
}

pub fn current_layout(window: &Window, mode: PanelMode) -> tauri::Result<ShellLayout> {
    let size = window.inner_size()?;
    let scale = window.scale_factor()?;
    Ok(compute_layout(size.width, size.height, scale, mode))
}

pub fn apply_layout(window: &Window, mode: PanelMode) -> tauri::Result<()> {
    let layout = current_layout(window, mode)?;
    for webview in window.webviews() {
        let rect = match webview.label() {
            TAB_STRIP_LABEL => layout.tab_strip,
            AGENT_LABEL => layout.panel,
            label if label.starts_with(TAB_LABEL_PREFIX) => layout.page,
            _ => continue,
        };
        place(&webview, rect)?;
    }
    Ok(())
}

pub fn place(webview: &Webview, rect: Rect) -> tauri::Result<()> {
    webview.set_position(PhysicalPosition::new(rect.x, rect.y))?;
    webview.set_size(PhysicalSize::new(rect.w, rect.h))
}

fn add_shell_child(window: &Window, label: &str, page: &str, rect: Rect) -> tauri::Result<Webview> {
    window.add_child(
        WebviewBuilder::new(label, WebviewUrl::App(page.into())),
        PhysicalPosition::new(rect.x, rect.y),
        PhysicalSize::new(rect.w, rect.h),
    )
}
