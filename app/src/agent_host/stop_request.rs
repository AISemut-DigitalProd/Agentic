use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{MutexGuard, TryLockError};

use agentic_core::ui_text::STOPPING_LOG;
use tauri::{AppHandle, Manager};

use super::panel_ui::emit_log;
use super::{AgentHost, HostRuntime};

#[derive(Default)]
pub struct StopRequest(AtomicBool);

impl StopRequest {
    fn raise(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn take(&self) -> bool {
        self.0.swap(false, Ordering::SeqCst)
    }
}

pub(super) fn request_stop(app: &AppHandle) -> bool {
    let host = app.state::<AgentHost>();
    host.stop_request.raise();
    let Some(mut runtime) = try_runtime(&host) else {
        emit_log(app, STOPPING_LOG);
        return false;
    };
    host.stop_request.take();
    if let Some(runtime) = runtime.as_mut() {
        runtime.stop();
    }
    true
}

pub(super) fn honor_stop_request(host: &AgentHost, runtime: &mut HostRuntime) {
    if host.stop_request.take() {
        runtime.stop();
    }
}

fn try_runtime(host: &AgentHost) -> Option<MutexGuard<'_, Option<HostRuntime>>> {
    match host.runtime.try_lock() {
        Ok(guard) => Some(guard),
        Err(TryLockError::Poisoned(poisoned)) => Some(poisoned.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    }
}
