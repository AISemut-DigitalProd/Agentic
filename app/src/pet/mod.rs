pub mod ask;
mod bubble;
mod clock;
pub mod commands;
mod geometry;
mod host;
mod interrupt;
mod motion;
mod roam;
mod upkeep;
mod view;
mod window;

use agentic_core::diagnostics::log_error;
use tauri::AppHandle;

pub use bubble::announce;
pub use host::PetHost;

const PET_LOG_SOURCE: &str = "pet";

pub fn start(app: &AppHandle) {
    if let Err(error) = window::open(app) {
        log_error(PET_LOG_SOURCE, &error.to_string());
        return;
    }
    roam::spawn(app.clone());
    upkeep::spawn(app.clone());
}
