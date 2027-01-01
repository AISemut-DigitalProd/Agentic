pub mod chrome_cdp;
pub mod slancar_mcp;
mod ws_client;

use agentic_core::agent::{BrowserPort, EvalFuture};
use agentic_core::settings::{AgentSettings, load_settings};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit_log;
use crate::bridge::{JS_ACTIONS, WebviewBrowser};
use crate::state::AppState;

const EXTERNAL_BROWSER_ACTIONS: [&str; 11] = [
    "navigate",
    "back",
    "open_tab",
    "switch_tab",
    "close_tab",
    "list_tabs",
    "screenshot",
    "inspect_visual",
    "vision_analyze",
    "inspect_page",
    "browser_diagnostics",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserBackend {
    Integrated,
    SlancarMcp,
    ChromeCdp,
}

impl BrowserBackend {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "slancar_mcp" => Self::SlancarMcp,
            "chrome_cdp" => Self::ChromeCdp,
            _ => Self::Integrated,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Integrated => "integrated",
            Self::SlancarMcp => "slancar_mcp",
            Self::ChromeCdp => "chrome_cdp",
        }
    }
}

pub struct RouterBrowser {
    app: AppHandle,
    integrated: WebviewBrowser,
}

impl RouterBrowser {
    pub fn new(app: AppHandle) -> Self {
        let integrated = WebviewBrowser::new(app.clone());
        Self { app, integrated }
    }

    fn settings(&self) -> AgentSettings {
        load_settings(&self.app.state::<AppState>().paths)
    }
}

impl BrowserPort for RouterBrowser {
    fn has_active_page(&self) -> bool {
        let settings = self.settings();
        match BrowserBackend::parse(&settings.browser_backend) {
            BrowserBackend::Integrated => self.integrated.has_active_page(),
            BrowserBackend::SlancarMcp | BrowserBackend::ChromeCdp => true,
        }
    }

    fn eval(&self, js: &str) -> EvalFuture {
        let settings = self.settings();
        match BrowserBackend::parse(&settings.browser_backend) {
            BrowserBackend::Integrated => self.integrated.eval(js),
            BrowserBackend::SlancarMcp => {
                let code = js.to_string();
                Box::pin(async move { slancar_mcp::eval_js(&code).await })
            }
            BrowserBackend::ChromeCdp => {
                let code = js.to_string();
                let url = settings.chrome_cdp_url;
                Box::pin(async move { chrome_cdp::eval_js(&url, &code).await })
            }
        }
    }
}

pub fn is_external_browser_action(name: &str) -> bool {
    JS_ACTIONS.contains(&name) || EXTERNAL_BROWSER_ACTIONS.contains(&name)
}

pub async fn run_external_action(
    app: AppHandle,
    backend: BrowserBackend,
    cdp_url: String,
    name: String,
    action: Value,
    js_code: Option<String>,
) -> String {
    let res = match backend {
        BrowserBackend::SlancarMcp => slancar_mcp::execute_action(&name, &action, js_code).await,
        BrowserBackend::ChromeCdp => chrome_cdp::execute_action(&cdp_url, &name, &action, js_code).await,
        BrowserBackend::Integrated => Ok(String::new()),
    };
    match res {
        Ok(out) => format!("[{}] {name}: {out}", backend.id()),
        Err(err) => {
            emit_log(&app, &format!("  ↳ [{}] error: {err}", backend.id()));
            format!("[{}] {name} error: {err}", backend.id())
        }
    }
}

pub async fn status_json(settings: &AgentSettings) -> Value {
    let slancar = slancar_mcp::probe().await;
    let chrome = chrome_cdp::probe(&settings.chrome_cdp_url).await;
    json!({
        "backend": BrowserBackend::parse(&settings.browser_backend).id(),
        "chromeCdpUrl": settings.chrome_cdp_url,
        "editorCommand": settings.editor_command,
        "integrated": { "available": true, "status": "Ready · Built-in WKWebView + VPN & Privacy Shield" },
        "slancarMcp": slancar,
        "chromeCdp": chrome,
    })
}
