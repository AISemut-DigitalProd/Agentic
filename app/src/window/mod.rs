pub mod layout;
mod room;
pub mod shell_guard;

#[cfg(target_os = "macos")]
use tauri::{LogicalPosition, LogicalSize};
#[cfg(not(target_os = "macos"))]
use tauri::PhysicalPosition;
use tauri::{AppHandle, Manager, PhysicalSize, Webview, WebviewBuilder, WebviewUrl, Window};

use crate::state::AppState;

use layout::{PanelMode, Rect, ShellLayout, compute_layout};
use room::{ContentRoom, track_content_room};

pub const MAIN_WINDOW: &str = "main";
pub const TAB_STRIP_LABEL: &str = "tabstrip";
pub const AGENT_LABEL: &str = "agent";
pub const TAB_LABEL_PREFIX: &str = "tab-";
const WINDOW_TITLE: &str = "MochiAgent";
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 820.0;
const MIN_WINDOW_WIDTH: f64 = 900.0;
const MIN_WINDOW_HEIGHT: f64 = 600.0;
const TAB_STRIP_PAGE: &str = "tabs.html";
const AGENT_PAGE: &str = "agent.html";

pub fn build_main_window(app: &AppHandle) -> tauri::Result<Window> {
    let window = tauri::window::WindowBuilder::new(app, MAIN_WINDOW)
        .title(WINDOW_TITLE)
        .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .min_inner_size(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)
        .build()?;
    app.manage(ContentRoom::default());
    track_content_room(&window)?;
    let mode = app.state::<AppState>().panel_mode();
    let layout = current_layout(&window, mode)?;
    add_shell_child(&window, AGENT_LABEL, AGENT_PAGE, layout.panel)?;
    add_shell_child(&window, TAB_STRIP_LABEL, TAB_STRIP_PAGE, layout.tab_strip)?;
    let _ = apply_layout(&window, mode);
    Ok(window)
}

pub fn current_layout(window: &Window, mode: PanelMode) -> tauri::Result<ShellLayout> {
    let scale = window.scale_factor()?;
    let room = window
        .try_state::<ContentRoom>()
        .and_then(|room| room.physical(scale));
    let size = match room {
        Some(size) => size,
        None => macos_content_size(window, scale).unwrap_or(window.inner_size()?),
    };
    Ok(compute_layout(size.width, size.height, scale, mode))
}

#[cfg(target_os = "macos")]
fn macos_content_size(window: &Window, scale: f64) -> Option<PhysicalSize<u32>> {
    use objc2_app_kit::NSWindow;

    let ptr = window.ns_window().ok()?;
    if ptr.is_null() {
        return None;
    }
    let ns_window = unsafe { &*(ptr as *const NSWindow) };
    let rect = ns_window.contentLayoutRect();
    if rect.size.width <= 0.0 || rect.size.height <= 0.0 {
        return None;
    }
    Some(PhysicalSize::new(
        (rect.size.width * scale).round() as u32,
        (rect.size.height * scale).round() as u32,
    ))
}

#[cfg(not(target_os = "macos"))]
fn macos_content_size(_window: &Window, _scale: f64) -> Option<PhysicalSize<u32>> {
    None
}

pub fn apply_layout(window: &Window, mode: PanelMode) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let win = window.clone();
        return window.run_on_main_thread(move || {
            let Ok(layout) = current_layout(&win, mode) else {
                return;
            };
            let active = win
                .try_state::<AppState>()
                .and_then(|state| state.registry().active().map(|tab| tab.id));
            let full = mode == PanelMode::Full || mode == PanelMode::Ide;
            let show_strip = mode != PanelMode::Ide;
            for webview in win.webviews() {
                let (rect, visible) = match webview.label() {
                    TAB_STRIP_LABEL => (layout.tab_strip, show_strip),
                    AGENT_LABEL => (layout.panel, true),
                    label if label.starts_with(TAB_LABEL_PREFIX) => {
                        let tab_id = label
                            .strip_prefix(TAB_LABEL_PREFIX)
                            .and_then(|s| s.parse::<u64>().ok());
                        (layout.page, !full && tab_id.is_some() && tab_id == active)
                    }
                    _ => continue,
                };
                let _ = place(&webview, rect);
                if visible {
                    let _ = webview.show();
                } else {
                    let _ = webview.hide();
                }
            }
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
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
}

pub fn place(webview: &Webview, rect: Rect) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        return webview.with_webview(move |platform| unsafe {
            use objc2_app_kit::NSAutoresizingMaskOptions;
            use objc2_foundation::{NSPoint, NSRect, NSSize};
            use objc2_web_kit::WKWebView;

            let view = &*(platform.inner() as *const WKWebView);
            let Some(parent) = view.superview() else {
                return;
            };
            let window_scale = view
                .window()
                .map(|w| w.backingScaleFactor())
                .unwrap_or(1.0)
                .max(1.0);
            let x = f64::from(rect.x) / window_scale;
            let y = f64::from(rect.y) / window_scale;
            let w = f64::from(rect.w) / window_scale;
            let h = f64::from(rect.h) / window_scale;
            let (layout_origin_y, layout_h) = view
                .window()
                .map(|w| {
                    let r = w.contentLayoutRect();
                    (r.origin.y, r.size.height)
                })
                .unwrap_or_else(|| (0.0, parent.bounds().size.height));
            let origin_y = if parent.isFlipped() {
                y
            } else {
                layout_origin_y + layout_h - y - h
            };
            view.setAutoresizingMask(NSAutoresizingMaskOptions::empty());
            view.setFrame(NSRect::new(NSPoint::new(x, origin_y), NSSize::new(w, h)));
            view.setNeedsDisplay(true);
            parent.setNeedsDisplay(true);
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        webview.set_position(PhysicalPosition::new(rect.x, rect.y))?;
        webview.set_size(PhysicalSize::new(rect.w, rect.h))
    }
}

fn add_shell_child(window: &Window, label: &str, page: &str, rect: Rect) -> tauri::Result<Webview> {
    let scale = window.scale_factor().unwrap_or(1.0).max(1.0);
    #[cfg(target_os = "macos")]
    {
        return window.add_child(
            WebviewBuilder::new(label, WebviewUrl::App(page.into())),
            LogicalPosition::new(f64::from(rect.x) / scale, f64::from(rect.y) / scale),
            LogicalSize::new(f64::from(rect.w) / scale, f64::from(rect.h) / scale),
        );
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = scale;
        window.add_child(
            WebviewBuilder::new(label, WebviewUrl::App(page.into())),
            PhysicalPosition::new(rect.x, rect.y),
            PhysicalSize::new(rect.w, rect.h),
        )
    }
}
