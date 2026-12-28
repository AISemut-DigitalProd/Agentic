use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agentic_core::agent::PageGuards;
use agentic_core::net::WebCaches;
use agentic_core::parental::ParentalService;
use agentic_core::settings::{AppPaths, write_private};
use agentic_core::skills::RecorderSession;
use agentic_core::tabs::TabRegistry;
use agentic_core::vault::EgressHub;
use agentic_linux::desktop::DesktopControl;

use crate::agent_host::VoiceInput;
use crate::agent_host::local_clock::local_clock;
use crate::window::layout::PanelMode;

pub struct AppState {
    pub tabs: Mutex<TabRegistry>,
    pub panel_mode: Mutex<PanelMode>,
    pub paths: AppPaths,
    pub page_guards: Mutex<PageGuards>,
    pub desktop: Arc<DesktopControl>,
    pub voice: Arc<VoiceInput>,
    pub egress: Arc<EgressHub>,
    pub web_caches: Arc<WebCaches>,
    pub recorder: RecorderSession,
    pub parental: Arc<ParentalService>,
    agent_running: AtomicBool,
    agent_tab: Mutex<Option<u64>>,
}

impl AppState {
    pub fn load(paths: AppPaths) -> Self {
        Self {
            tabs: Mutex::new(TabRegistry::default()),
            panel_mode: Mutex::new(PanelMode::Full),
            desktop: Arc::new(DesktopControl::new(&paths.data_dir)),
            voice: Arc::new(VoiceInput::new(paths.clone())),
            egress: Arc::new(EgressHub::for_paths(&paths)),
            web_caches: Arc::new(WebCaches::for_paths(&paths)),
            recorder: RecorderSession::default(),
            parental: Arc::new(ParentalService::open(&paths, local_clock())),
            paths,
            page_guards: Mutex::default(),
            agent_running: AtomicBool::new(false),
            agent_tab: Mutex::default(),
        }
    }

    pub fn registry(&self) -> MutexGuard<'_, TabRegistry> {
        self.tabs.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn guards(&self) -> MutexGuard<'_, PageGuards> {
        self.page_guards
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn agent_running(&self) -> bool {
        self.agent_running.load(Ordering::SeqCst)
    }

    pub fn set_agent_running(&self, running: bool) {
        self.agent_running.store(running, Ordering::SeqCst);
    }

    pub fn agent_tab(&self) -> Option<u64> {
        *self
            .agent_tab
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub fn pin_agent_tab(&self, id: Option<u64>) {
        *self
            .agent_tab
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = id;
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
        write_private(&self.paths.session_file(), &session.to_string())
    }
}
