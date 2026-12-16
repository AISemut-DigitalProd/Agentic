use agentic_core::agent::{BrowserPort, EvalFuture, NO_ACTIVE_TAB};
use tauri::AppHandle;

use super::eval::eval;
use crate::tabs::active_webview;

pub struct WebviewBrowser {
    app: AppHandle,
}

impl WebviewBrowser {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

impl BrowserPort for WebviewBrowser {
    fn has_active_page(&self) -> bool {
        active_webview(&self.app).is_some()
    }

    fn eval(&self, js: &str) -> EvalFuture {
        let app = self.app.clone();
        let script = js.to_string();
        Box::pin(async move {
            let webview = active_webview(&app).ok_or_else(|| NO_ACTIVE_TAB.to_string())?;
            eval(&webview, &script).await
        })
    }
}
