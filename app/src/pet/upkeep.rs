use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};

use super::clock::now_secs;
use super::host::PetHost;
use super::view::view_of;
use super::window::PET_LABEL;

const UPKEEP_INTERVAL: Duration = Duration::from_secs(30);
const STATE_EVENT: &str = "petState";

pub fn spawn(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(UPKEEP_INTERVAL);
        loop {
            interval.tick().await;
            refresh(&app);
        }
    });
}

fn refresh(app: &AppHandle) {
    let host = app.state::<PetHost>();
    let view = {
        let mut runtime = host.lock();
        if !runtime.state.tick(now_secs()) {
            return;
        }
        host.save_state(&runtime);
        view_of(&runtime)
    };
    let _ = app.emit_to(PET_LABEL, STATE_EVENT, view);
}
