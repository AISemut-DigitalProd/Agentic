use std::sync::Arc;
use std::time::Duration;

use agentic_core::net::{FetchPolicy, fetch_text};
use agentic_core::settings::AppPaths;
use agentic_core::ui_text;
use agentic_core::watch::{LightFetchPort, NotifierPort, WatchChecker, WatchService, WatchStore};
use agentic_linux::notify::DesktopNotifier;
use tauri::AppHandle;
use tokio::runtime::Handle;

use super::automation_setup::automation_scheduler;
use super::panel_ui::emit_log;

const WATCH_FETCH_TIMEOUT: Duration = Duration::from_secs(20);

struct HttpLightFetch {
    runtime: Handle,
}

impl LightFetchPort for HttpLightFetch {
    fn fetch(&self, url: &str) -> Result<String, String> {
        let policy = FetchPolicy {
            timeout: WATCH_FETCH_TIMEOUT,
            ..FetchPolicy::public()
        };
        self.runtime
            .block_on(fetch_text(url, &policy))
            .map(|page| page.body)
    }
}

struct PanelNotifier {
    app: AppHandle,
    desktop: DesktopNotifier,
}

impl NotifierPort for PanelNotifier {
    fn notify(&self, title: &str, body: &str) {
        let line = ui_text::render(
            ui_text::WATCH_NOTIFY_LOG,
            &[("title", title), ("body", body)],
        );
        emit_log(&self.app, &line);
        let _ = self.desktop.send(title, body);
    }
}

pub(super) fn watch_service(app: &AppHandle, paths: &AppPaths) -> WatchService {
    let light = HttpLightFetch {
        runtime: tauri::async_runtime::handle().inner().clone(),
    };
    let notifier = PanelNotifier {
        app: app.clone(),
        desktop: DesktopNotifier::system(),
    };
    WatchService::new(
        automation_scheduler(paths),
        WatchStore::new(paths.watches_file()),
        WatchChecker::new(Arc::new(light), None),
        Arc::new(notifier),
    )
}
