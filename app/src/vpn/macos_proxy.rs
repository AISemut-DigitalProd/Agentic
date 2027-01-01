#[cfg(target_os = "macos")]
use std::ffi::{CString, c_char, c_void};
use std::process::Command;

#[cfg(target_os = "macos")]
#[link(name = "Network", kind = "framework")]
unsafe extern "C" {
    fn nw_endpoint_create_host(hostname: *const c_char, port: *const c_char) -> *mut c_void;
    fn nw_tls_create_options() -> *mut c_void;
    fn nw_proxy_config_create_http_connect(ep: *mut c_void, tls: *mut c_void) -> *mut c_void;
    fn nw_proxy_config_create_socksv5(ep: *mut c_void) -> *mut c_void;
    fn nw_proxy_config_set_failover_allowed(cfg: *mut c_void, allowed: bool);
    fn nw_proxy_config_add_excluded_domain(cfg: *mut c_void, domain: *const c_char);
    fn nw_release(obj: *mut c_void);
}

#[cfg(target_os = "macos")]
pub fn clear_webkit_proxy() {
    use objc2::msg_send;
    use objc2::runtime::AnyObject;
    use objc2_foundation::MainThreadMarker;
    use objc2_web_kit::WKWebsiteDataStore;
    let Some(mtm) = MainThreadMarker::new() else { return };
    unsafe {
        let store = WKWebsiteDataStore::defaultDataStore(mtm);
        let sel = objc2::sel!(setProxyConfigurations:);
        let ok: bool = msg_send![&*store, respondsToSelector: sel];
        if ok {
            let nil: *const AnyObject = std::ptr::null();
            let _: () = msg_send![&*store, setProxyConfigurations: nil];
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn clear_webkit_proxy() {}

#[cfg(target_os = "macos")]
pub fn apply_webkit_proxy(
    scheme: &str,
    host: &str,
    port: u16,
    bypass: &[String],
) -> Result<(), String> {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::MainThreadMarker;
    use objc2_web_kit::WKWebsiteDataStore;
    let mtm = MainThreadMarker::new().ok_or("Must apply WebKit proxy on main thread")?;
    unsafe {
        let store = WKWebsiteDataStore::defaultDataStore(mtm);
        let sel = objc2::sel!(setProxyConfigurations:);
        let ok: bool = msg_send![&*store, respondsToSelector: sel];
        if !ok {
            return Err("WKWebsiteDataStore.proxyConfigurations requires macOS 14+.".into());
        }
        let c_host = CString::new(host).map_err(|_| "Invalid proxy host".to_string())?;
        let c_port = CString::new(port.to_string()).map_err(|_| "Invalid proxy port".to_string())?;
        let ep = nw_endpoint_create_host(c_host.as_ptr(), c_port.as_ptr());
        if ep.is_null() {
            return Err("Failed to create Network.framework endpoint.".into());
        }
        let cfg = match scheme {
            "socks5" => nw_proxy_config_create_socksv5(ep),
            "https" => {
                let tls = nw_tls_create_options();
                let c = nw_proxy_config_create_http_connect(ep, tls);
                if !tls.is_null() {
                    nw_release(tls);
                }
                c
            }
            _ => nw_proxy_config_create_http_connect(ep, std::ptr::null_mut()),
        };
        nw_release(ep);
        if cfg.is_null() {
            return Err("Failed to create Network.framework proxy configuration.".into());
        }
        nw_proxy_config_set_failover_allowed(cfg, false);
        for domain in bypass {
            if let Ok(c_dom) = CString::new(domain.trim()) {
                nw_proxy_config_add_excluded_domain(cfg, c_dom.as_ptr());
            }
        }
        let ns_array = AnyClass::get(c"NSArray").ok_or("NSArray unavailable")?;
        let arr: *mut AnyObject = msg_send![ns_array, arrayWithObject: cfg as *mut AnyObject];
        let _: () = msg_send![&*store, setProxyConfigurations: arr];
        nw_release(cfg);
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn apply_webkit_proxy(_: &str, _: &str, _: u16, _: &[String]) -> Result<(), String> {
    Ok(())
}

pub fn detect_system_vpns() -> Vec<String> {
    let mut found = Vec::new();
    if let Ok(out) = Command::new("/usr/sbin/scutil").args(["--nc", "list"]).output() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.contains("(Connected)")
                && let Some(start) = line.find('"')
                && let Some(end) = line[start + 1..].find('"')
            {
                found.push(line[start + 1..start + 1 + end].to_string());
            }
        }
    }
    if Command::new("/usr/bin/pgrep").args(["-x", "Tailscaled"]).output().is_ok_and(|o| o.status.success()) {
        found.push("Tailscale".to_string());
    }
    if Command::new("/usr/bin/pgrep").args(["-f", "Cloudflare WARP"]).output().is_ok_and(|o| o.status.success()) {
        found.push("Cloudflare WARP".to_string());
    }
    found.sort();
    found.dedup();
    found
}
