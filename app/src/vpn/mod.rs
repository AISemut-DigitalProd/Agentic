mod doh_tunnel;
mod macos_proxy;
pub mod privacy_js;

use std::sync::{Mutex, OnceLock};

use agentic_core::settings::AgentSettings;
use serde_json::{Value, json};
use tauri::AppHandle;

use self::doh_tunnel::DohTunnel;
use self::macos_proxy::{apply_webkit_proxy, clear_webkit_proxy, detect_system_vpns};

pub const DOH_PROVIDERS: [(&str, &str, &str); 4] = [
    ("cloudflare", "Cloudflare 1.1.1.1 (DoH)", "https://1.1.1.1/dns-query"),
    ("adguard", "AdGuard DNS (DoH · Ad-block)", "https://94.140.14.14/resolve"),
    ("quad9", "Quad9 9.9.9.9 (DoH)", "https://9.9.9.9:5053/dns-query"),
    ("google", "Google 8.8.8.8 (DoH)", "https://8.8.8.8/resolve"),
];

#[derive(Default)]
struct VpnRuntime {
    mode: String,
    connected: bool,
    status: String,
    tunnel: Option<DohTunnel>,
}

fn state() -> &'static Mutex<VpnRuntime> {
    static VPN: OnceLock<Mutex<VpnRuntime>> = OnceLock::new();
    VPN.get_or_init(|| Mutex::new(VpnRuntime::default()))
}

pub fn doh_endpoint(id: &str) -> (&'static str, &'static str) {
    DOH_PROVIDERS
        .iter()
        .find(|(k, _, _)| *k == id)
        .map(|(_, label, url)| (*label, *url))
        .unwrap_or((DOH_PROVIDERS[0].1, DOH_PROVIDERS[0].2))
}

fn parse_bypass(raw: &str) -> Vec<String> {
    raw.split([',', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

pub fn apply_settings(app: &AppHandle, settings: &AgentSettings) -> Result<String, String> {
    let mode = settings.vpn_mode.trim().to_string();
    let bypass = parse_bypass(&settings.vpn_bypass_domains);
    match mode.as_str() {
        "" | "off" => {
            run_proxy_clear(app);
            set_state("off", false, "Direct connection (Off)".into(), None);
            Ok("Direct connection (Off)".into())
        }
        "doh_dpi" => {
            let (label, url) = doh_endpoint(&settings.vpn_doh_provider);
            let tunnel = DohTunnel::start(url.to_string())?;
            let port = tunnel.port();
            run_proxy_set(app, "http", "127.0.0.1", port, bypass)?;
            let summary = format!("Connected · Private Tunnel ({label} + Anti-DPI · 127.0.0.1:{port})");
            set_state("doh_dpi", true, summary.clone(), Some(tunnel));
            Ok(summary)
        }
        "proxy" => {
            let host = settings.vpn_proxy_host.trim().to_string();
            let port = settings.vpn_proxy_port;
            if host.is_empty() || port == 0 {
                run_proxy_clear(app);
                return Err("Proxy host and port are required.".into());
            }
            let scheme = match settings.vpn_proxy_scheme.trim() {
                "http" => "http",
                "https" => "https",
                _ => "socks5",
            };
            run_proxy_set(app, scheme, &host, port, bypass)?;
            let summary = format!("Connected · {} proxy ({host}:{port})", scheme.to_uppercase());
            set_state("proxy", true, summary.clone(), None);
            Ok(summary)
        }
        other => Err(format!("Unknown VPN mode '{other}'.")),
    }
}

fn run_proxy_clear(app: &AppHandle) {
    let _ = app.run_on_main_thread(clear_webkit_proxy);
}

fn run_proxy_set(
    app: &AppHandle,
    scheme: &str,
    host: &str,
    port: u16,
    bypass: Vec<String>,
) -> Result<(), String> {
    let scheme = scheme.to_string();
    let host = host.to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = tx.send(apply_webkit_proxy(&scheme, &host, port, &bypass));
    })
    .map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?
}

fn set_state(mode: &str, connected: bool, status: String, tunnel: Option<DohTunnel>) {
    if let Ok(mut rt) = state().lock() {
        rt.mode = mode.to_string();
        rt.connected = connected;
        rt.status = status;
        rt.tunnel = tunnel;
    }
}

pub fn status_json(settings: &AgentSettings) -> Value {
    let (connected, status) = state()
        .lock()
        .map(|rt| (rt.connected, rt.status.clone()))
        .unwrap_or_default();
    let status_text = if status.is_empty() { "Direct connection (Off)".into() } else { status };
    json!({
        "mode": settings.vpn_mode,
        "connected": connected,
        "status": status_text,
        "dohProvider": settings.vpn_doh_provider,
        "dohProviders": DOH_PROVIDERS.iter().map(|(id, label, _)| json!({"id": id, "label": label})).collect::<Vec<_>>(),
        "proxyScheme": settings.vpn_proxy_scheme,
        "proxyHost": settings.vpn_proxy_host,
        "proxyPort": settings.vpn_proxy_port,
        "bypassDomains": settings.vpn_bypass_domains,
        "adShield": settings.privacy_ad_shield,
        "systemVpns": detect_system_vpns(),
    })
}

pub fn test_tunnel(settings: &AgentSettings) -> Result<String, String> {
    let mut cmd = std::process::Command::new("/usr/bin/curl");
    cmd.args(["-sS", "--max-time", "10", "https://api.ipify.org?format=json"]);
    if let Ok(rt) = state().lock() {
        if rt.mode == "doh_dpi"
            && let Some(tunnel) = rt.tunnel.as_ref()
        {
            cmd.args(["-x", &format!("http://127.0.0.1:{}", tunnel.port())]);
        } else if rt.mode == "proxy" && !settings.vpn_proxy_host.trim().is_empty() {
            cmd.args(["-x", &format!("{}://{}:{}", settings.vpn_proxy_scheme, settings.vpn_proxy_host.trim(), settings.vpn_proxy_port)]);
        }
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let json: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    let ip = json["ip"].as_str().unwrap_or("unknown");
    Ok(format!("Tunnel reachable · Public IP: {ip}"))
}
