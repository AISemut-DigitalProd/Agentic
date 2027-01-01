use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

use agentic_core::settings::{load_settings, save_settings};
use agentic_linux::desktop::macos_permissions;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::agent_host::panel_ui::emit;
use crate::browser_backends::{self, BrowserBackend, chrome_cdp};
use crate::state::AppState;

const PILOT_EVENT: &str = "pilotRender";
const BROWSER_EVENT: &str = "browserBackendRender";
const ACCESSIBILITY_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
const SCREEN_URL: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PilotScopes {
    pub desktop: bool,
    pub files: bool,
    pub terminal: bool,
    pub mcp: bool,
    pub editor: bool,
}

impl Default for PilotScopes {
    fn default() -> Self {
        Self { desktop: true, files: true, terminal: true, mcp: true, editor: true }
    }
}

#[derive(Default)]
struct PilotState {
    active: bool,
    scopes: PilotScopes,
}

fn state() -> &'static Mutex<PilotState> {
    static PILOT: OnceLock<Mutex<PilotState>> = OnceLock::new();
    PILOT.get_or_init(|| Mutex::new(PilotState::default()))
}

pub fn is_pilot_active() -> bool {
    state().lock().map(|s| s.active).unwrap_or(false)
}

pub fn pilot_prompt() -> String {
    let scopes = state().lock().map(|s| s.scopes.clone()).unwrap_or_default();
    let mut lines = vec![
        "\n\n=== MOCHIPILOT FULL DESKTOP & WORKSPACE MODE (ACTIVE) ===".to_string(),
        "Prefer direct structured tools (Files, Terminal, MCP, Editor) over blind GUI clicking when faster and safer:".to_string(),
    ];
    if scopes.desktop {
        lines.push("- Desktop GUI: open_app, desktop_focus, desktop_snapshot, screen_text, desktop_click_mark/desktop_click, desktop_type, desktop_key (cmd/shift/alt/ctrl), desktop_scroll.".into());
    }
    if scopes.files {
        lines.push("- Files: read_file, write_file, patch_file, find_files, organize_files, open_path, and rollback for undo.".into());
    }
    if scopes.terminal {
        lines.push("- Terminal & Code: terminal (sandboxed shell), process_manage (start/list/logs/stop), execute_python, execute_rust, run_script.".into());
    }
    if scopes.mcp {
        lines.push("- MCP: list_mcp, mcp_tools, mcp, mcp_resource, mcp_prompt to drive connected external tools.".into());
    }
    if scopes.editor {
        lines.push("- Editor Bridge: editor_context (inspect numbered lines), editor_patch (surgical edit), editor_open (open file:line in VS Code/Cursor/Antigravity/Zed).".into());
    }
    lines.push("- Always verify outcomes after actions and request approval before destructive changes.".into());
    lines.join("\n")
}

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    match op {
        "pilotStatus" => emit_pilot(app),
        "pilotToggle" => {
            if let Ok(mut s) = state().lock() {
                s.active = payload["active"].as_bool().unwrap_or(!s.active);
            }
            emit_pilot(app);
        }
        "pilotScope" => {
            if let Ok(mut s) = state().lock() {
                if let Some(v) = payload["desktop"].as_bool() { s.scopes.desktop = v; }
                if let Some(v) = payload["files"].as_bool() { s.scopes.files = v; }
                if let Some(v) = payload["terminal"].as_bool() { s.scopes.terminal = v; }
                if let Some(v) = payload["mcp"].as_bool() { s.scopes.mcp = v; }
                if let Some(v) = payload["editor"].as_bool() { s.scopes.editor = v; }
            }
            emit_pilot(app);
        }
        "pilotOpenPrivacy" => open_privacy(payload["pane"].as_str().unwrap_or("accessibility")),
        "browserBackendPage" => emit_browser_status(app, None),
        "browserBackendSave" => save_browser_backend(app, payload),
        "chromeLaunchCdp" => launch_chrome_cdp(app, payload),
        _ => return false,
    }
    true
}

fn emit_pilot(app: &AppHandle) {
    let (accessibility, screen_recording) = macos_permissions();
    let (active, scopes) = state()
        .lock()
        .map(|s| (s.active, s.scopes.clone()))
        .unwrap_or((false, PilotScopes::default()));
    let settings = load_settings(&app.state::<AppState>().paths);
    emit(
        app,
        PILOT_EVENT,
        json!({
            "active": active,
            "scopes": scopes,
            "accessibility": accessibility,
            "screenRecording": screen_recording,
            "browserBackend": BrowserBackend::parse(&settings.browser_backend).id(),
        }),
    );
}

fn save_browser_backend(app: &AppHandle, payload: &Value) {
    let paths = &app.state::<AppState>().paths;
    let mut settings = load_settings(paths);
    if let Some(raw) = payload["backend"].as_str() {
        settings.browser_backend = BrowserBackend::parse(raw).id().to_string();
    }
    if let Some(url) = payload["chromeCdpUrl"].as_str()
        && !url.trim().is_empty()
    {
        settings.chrome_cdp_url = url.trim().trim_end_matches('/').to_string();
    }
    if let Some(ed) = payload["editorCommand"].as_str()
        && !ed.trim().is_empty()
    {
        settings.editor_command = ed.trim().to_string();
    }
    let _ = save_settings(paths, &settings);
    emit_pilot(app);
    emit_browser_status(app, Some("Browser engine settings saved.".into()));
}

fn launch_chrome_cdp(app: &AppHandle, payload: &Value) {
    let port = payload["port"].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(9222);
    let profile = app.state::<AppState>().paths.data_dir.join("chrome-cdp-profile");
    let msg = match chrome_cdp::launch_chrome(port, &profile) {
        Ok(ok) => ok,
        Err(err) => err,
    };
    emit_browser_status(app, Some(msg));
}

fn emit_browser_status(app: &AppHandle, notice: Option<String>) {
    let settings = load_settings(&app.state::<AppState>().paths);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut status = browser_backends::status_json(&settings).await;
        if let Some(text) = notice {
            status["notice"] = json!(text);
        }
        emit(&app, BROWSER_EVENT, status);
    });
}

fn open_privacy(pane: &str) {
    let url = if pane == "screen" { SCREEN_URL } else { ACCESSIBILITY_URL };
    let _ = Command::new("/usr/bin/open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}
