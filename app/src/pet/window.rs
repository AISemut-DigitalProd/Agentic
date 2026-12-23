use agentic_core::pet::placement::home_to_point;
use tauri::{AppHandle, Manager, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use super::geometry::scaled_extent;
use super::host::PetHost;
use super::motion::{frame_of, place};

pub const PET_LABEL: &str = "pet";
const PET_PAGE: &str = "pet/pet.html";
const PET_TITLE: &str = "AISemut";

pub fn open(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let (mode, prefs) = {
        let host = app.state::<PetHost>();
        let runtime = host.lock();
        (runtime.mode, runtime.prefs)
    };
    let extent = mode.extent();
    let window = WebviewWindowBuilder::new(app, PET_LABEL, WebviewUrl::App(PET_PAGE.into()))
        .title(PET_TITLE)
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .visible(false)
        .inner_size(f64::from(extent.width), f64::from(extent.height))
        .build()?;
    if let Some(frame) = frame_of(&window) {
        let size = scaled_extent(extent, frame.scale);
        let _ = window.set_size(PhysicalSize::new(size.width, size.height));
        place(&window, home_to_point(prefs.home, frame.area, size));
    }
    if !prefs.hidden {
        window.show()?;
    }
    Ok(window)
}
