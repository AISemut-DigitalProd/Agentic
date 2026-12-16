use std::fs;
use std::sync::{Mutex, MutexGuard, PoisonError};

use agentic_core::settings::AppPaths;
use agentic_core::tabs::TabRegistry;
use serde_json::Value;

use crate::window::layout::PanelMode;

pub struct AppState {
    pub tabs: Mutex<TabRegistry>,
    pub panel_mode: Mutex<PanelMode>,
    pub paths: AppPaths,
}

impl AppState {
    pub fn load(paths: AppPaths) -> Self {
        let session = fs::read_to_string(paths.session_file())
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .unwrap_or(Value::Null);
        Self {
            tabs: Mutex::new(TabRegistry::from_session(&session)),
            panel_mode: Mutex::new(PanelMode::default()),
            paths,
        }
    }

    pub fn registry(&self) -> MutexGuard<'_, TabRegistry> {
        self.tabs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn panel_mode(&self) -> PanelMode {
        *self
            .panel_mode
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn set_panel_mode(&self, mode: PanelMode) {
        *self
            .panel_mode
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = mode;
    }

    pub fn persist_session(&self) -> std::io::Result<()> {
        let session = self.registry().to_session();
        fs::create_dir_all(&self.paths.data_dir)?;
        fs::write(self.paths.session_file(), session.to_string())
    }
}
