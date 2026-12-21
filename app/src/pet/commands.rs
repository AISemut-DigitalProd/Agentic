use agentic_core::pet::{ActionOutcome, SizeMode};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewWindow, command};

use super::clock::now_secs;
use super::host::PetHost;
use super::interrupt::allows_interrupt;
use super::motion;
use super::view::{PetView, view_of};
use super::window::PET_LABEL;

const MAX_NAME_CHARS: usize = 24;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionReply {
    ok: bool,
    animation: String,
    message: String,
    leveled_up: bool,
    view: PetView,
}

fn pet_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(PET_LABEL)
        .ok_or_else(|| "pet window is not open".to_string())
}

#[command]
pub async fn pet_ready(app: AppHandle) -> PetView {
    let host = app.state::<PetHost>();
    let mut runtime = host.lock();
    if runtime.state.tick(now_secs()) {
        host.save_state(&runtime);
    }
    view_of(&runtime)
}

#[command]
pub async fn pet_resize(app: AppHandle, mode: String) -> Result<PetView, String> {
    let mode = SizeMode::parse(&mode).ok_or_else(|| format!("unknown size mode {mode}"))?;
    let window = pet_window(&app)?;
    let host = app.state::<PetHost>();
    motion::resize(&window, &host, mode);
    Ok(view_of(&host.lock()))
}

#[command]
pub async fn pet_drag_begin(app: AppHandle) -> Result<(), String> {
    let window = pet_window(&app)?;
    motion::begin_drag(&window, &app.state::<PetHost>());
    Ok(())
}

#[command]
pub async fn pet_drag_move(app: AppHandle, dx: f64, dy: f64) -> Result<(), String> {
    let window = pet_window(&app)?;
    motion::drag_to(&window, &app.state::<PetHost>(), dx, dy);
    Ok(())
}

#[command]
pub async fn pet_drag_end(app: AppHandle) -> Result<(), String> {
    let window = pet_window(&app)?;
    motion::end_drag(&window, &app.state::<PetHost>());
    Ok(())
}

#[command]
pub async fn pet_action(app: AppHandle, name: String) -> ActionReply {
    let host = app.state::<PetHost>();
    let mut runtime = host.lock();
    let outcome = runtime.state.apply_action(&name, now_secs());
    if outcome.ok {
        host.save_state(&runtime);
    }
    reply_of(outcome, view_of(&runtime))
}

fn reply_of(outcome: ActionOutcome, view: PetView) -> ActionReply {
    ActionReply {
        ok: outcome.ok,
        animation: outcome.animation,
        message: outcome.message,
        leveled_up: outcome.leveled_up,
        view,
    }
}

#[command]
pub async fn pet_preference(app: AppHandle, key: String, value: bool) -> Result<PetView, String> {
    let host = app.state::<PetHost>();
    let mut runtime = host.lock();
    if !runtime.prefs.set_flag(&key, value) {
        return Err(format!("unknown preference {key}"));
    }
    runtime.wander_target = None;
    host.save_prefs(&runtime);
    Ok(view_of(&runtime))
}

#[command]
pub async fn pet_hide(app: AppHandle) -> Result<(), String> {
    let window = pet_window(&app)?;
    app.state::<PetHost>().lock().visible = false;
    window.hide().map_err(|error| error.to_string())
}

#[command]
pub async fn pet_rename(app: AppHandle, name: String) -> PetView {
    let host = app.state::<PetHost>();
    let mut runtime = host.lock();
    let trimmed: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
    if !trimmed.is_empty() {
        runtime.state.name = trimmed;
        host.save_state(&runtime);
    }
    view_of(&runtime)
}

#[command]
pub async fn pet_can_interrupt(app: AppHandle, tab_hidden: bool) -> bool {
    let host = app.state::<PetHost>();
    let runtime = host.lock();
    allows_interrupt(&runtime, now_secs(), tab_hidden)
}
