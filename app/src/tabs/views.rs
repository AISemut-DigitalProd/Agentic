use std::sync::OnceLock;

#[cfg(target_os = "macos")]
use tauri::{LogicalPosition, LogicalSize};
#[cfg(not(target_os = "macos"))]
use tauri::{PhysicalPosition, PhysicalSize};
use tauri::webview::PageLoadEvent;
use tauri::{AppHandle, Manager, Url, Webview, WebviewBuilder, WebviewUrl};

use super::parental::{guard_loaded_page, navigation_allowed};
use super::visits::note_visit;
use super::{BLANK_URL, NEW_TAB_TITLE};
use crate::bridge::recorder::RECORDER_JS;
use crate::bridge::{
    DIAGNOSTICS_JS, WEBMCP_JS, dialog, follow_navigation, resume_after_load, upload, webmcp_consent,
};
use agentic_core::settings::load_settings;
use crate::state::AppState;
use crate::vpn::privacy_js::PRIVACY_SHIELD_JS;
use crate::window::layout::PanelMode;
use crate::window::{MAIN_WINDOW, TAB_LABEL_PREFIX, current_layout};

const NEW_TAB_PAGE: &str = "newtab.html";
const DEFAULT_NEWTAB_URL: &str = "tauri://localhost/newtab.html";
static NEWTAB_URL: OnceLock<String> = OnceLock::new();

pub fn tab_label(id: u64) -> String {
    format!("{TAB_LABEL_PREFIX}{id}")
}

pub fn tab_id_of(label: &str) -> Option<u64> {
    label.strip_prefix(TAB_LABEL_PREFIX)?.parse().ok()
}

pub fn is_internal_newtab_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.is_empty()
        || lower == BLANK_URL
        || (lower.ends_with("/newtab.html")
            && (lower.starts_with("tauri://")
                || lower.starts_with("http://tauri.localhost")
                || lower.starts_with("https://tauri.localhost")))
}

fn webview_url_for(raw: &str) -> tauri::Result<WebviewUrl> {
    if is_internal_newtab_url(raw) {
        return Ok(WebviewUrl::App(NEW_TAB_PAGE.into()));
    }
    let parsed = Url::parse(raw).map_err(tauri::Error::InvalidUrl)?;
    Ok(WebviewUrl::External(parsed))
}

pub fn create_tab_webview(app: &AppHandle, id: u64, url: &str) -> tauri::Result<Webview> {
    let window = app
        .get_window(MAIN_WINDOW)
        .ok_or(tauri::Error::WindowNotFound)?;
    let webview_url = webview_url_for(url)?;
    let navigation_app = app.clone();
    let ad_shield = load_settings(&app.state::<AppState>().paths).privacy_ad_shield;
    let mut builder = WebviewBuilder::new(tab_label(id), webview_url)
        .on_navigation(move |url| {
            if is_internal_newtab_url(url.as_str()) {
                return true;
            }
            let allowed = navigation_allowed(&navigation_app, id, url);
            if allowed {
                follow_navigation(&navigation_app, id, url);
            }
            allowed
        })
        .initialization_script(WEBMCP_JS)
        .initialization_script(DIAGNOSTICS_JS)
        .initialization_script(RECORDER_JS)
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let loaded = payload.url().as_str();
                if is_internal_newtab_url(loaded) {
                    let _ = NEWTAB_URL.set(loaded.to_string());
                    record_page(&webview, Some(BLANK_URL), Some(NEW_TAB_TITLE));
                    return;
                }
                record_page(&webview, Some(loaded), None);
                guard_loaded_page(&webview);
                resume_after_load(&webview);
            }
        })
        .on_document_title_changed(|webview, title| {
            if let Ok(current) = webview.url()
                && is_internal_newtab_url(current.as_str())
            {
                return;
            }
            record_page(&webview, None, Some(&title));
        });
    if ad_shield {
        builder = builder.initialization_script(PRIVACY_SHIELD_JS);
    }
    let mode = app.state::<AppState>().panel_mode();
    let page = current_layout(&window, mode)?.page;
    #[cfg(target_os = "macos")]
    let webview = {
        let scale = window.scale_factor().unwrap_or(1.0).max(1.0);
        window.add_child(
            builder,
            LogicalPosition::new(f64::from(page.x) / scale, f64::from(page.y) / scale),
            LogicalSize::new(f64::from(page.w) / scale, f64::from(page.h) / scale),
        )?
    };
    #[cfg(not(target_os = "macos"))]
    let webview = window.add_child(
        builder,
        PhysicalPosition::new(page.x, page.y),
        PhysicalSize::new(page.w, page.h),
    )?;
    let _ = crate::window::place(&webview, page);
    dialog::attach(&webview, app.clone(), id);
    upload::attach(&webview, app.clone(), id);
    webmcp_consent::attach(&webview, app.clone());
    Ok(webview)
}

pub fn navigate_tab_webview(app: &AppHandle, id: u64, url: &str) -> tauri::Result<()> {
    let Some(webview) = app.get_webview(&tab_label(id)) else {
        return Ok(());
    };
    let parsed = Url::parse(url).map_err(tauri::Error::InvalidUrl)?;
    webview.navigate(parsed)
}

pub fn go_home_webview(app: &AppHandle, id: u64) -> tauri::Result<()> {
    let target = NEWTAB_URL.get().map(String::as_str).unwrap_or(DEFAULT_NEWTAB_URL);
    let Some(webview) = app.get_webview(&tab_label(id)) else {
        return Ok(());
    };
    if let Ok(parsed) = Url::parse(target) {
        webview.navigate(parsed)?;
    }
    Ok(())
}

pub fn go_back_webview(app: &AppHandle, id: u64) -> tauri::Result<()> {
    let Some(webview) = app.get_webview(&tab_label(id)) else {
        return Ok(());
    };
    #[cfg(target_os = "macos")]
    {
        return webview.with_webview(|platform| unsafe {
            use objc2_web_kit::WKWebView;
            let view = &*(platform.inner() as *const WKWebView);
            view.goBack();
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        webview.eval("history.back()")
    }
}

pub fn go_forward_webview(app: &AppHandle, id: u64) -> tauri::Result<()> {
    let Some(webview) = app.get_webview(&tab_label(id)) else {
        return Ok(());
    };
    #[cfg(target_os = "macos")]
    {
        return webview.with_webview(|platform| unsafe {
            use objc2_web_kit::WKWebView;
            let view = &*(platform.inner() as *const WKWebView);
            view.goForward();
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        webview.eval("history.forward()")
    }
}

pub fn reload_tab_webview(app: &AppHandle, id: u64) -> tauri::Result<()> {
    let Some(webview) = app.get_webview(&tab_label(id)) else {
        return Ok(());
    };
    #[cfg(target_os = "macos")]
    {
        return webview.with_webview(|platform| unsafe {
            use objc2_web_kit::WKWebView;
            let view = &*(platform.inner() as *const WKWebView);
            view.reload();
        });
    }
    #[cfg(not(target_os = "macos"))]
    {
        webview.eval("location.reload()")
    }
}

pub fn show_only_active(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let full = matches!(state.panel_mode(), PanelMode::Full | PanelMode::Ide);
    let active = state.registry().active().map(|tab| tab.id);
    for (label, webview) in app.webviews() {
        let Some(id) = tab_id_of(&label) else {
            continue;
        };
        if !full && Some(id) == active {
            webview.show()?;
        } else {
            webview.hide()?;
        }
    }
    Ok(())
}

pub fn active_webview(app: &AppHandle) -> Option<Webview> {
    let id = app.state::<AppState>().registry().active()?.id;
    app.get_webview(&tab_label(id))
}

fn record_page(webview: &Webview, url: Option<&str>, title: Option<&str>) {
    let Some(id) = tab_id_of(webview.label()) else {
        return;
    };
    let app = webview.app_handle();
    app.state::<AppState>().registry().update(id, url, title);
    let _ = super::tabs_changed(app);
    if url.is_some_and(is_internal_newtab_url) {
        return;
    }
    note_tab_visit(webview, id, url.is_some());
    if title.is_some() {
        label_topic(app, id);
    }
}

fn label_topic(app: &AppHandle, id: u64) {
    let tab = app
        .state::<AppState>()
        .registry()
        .tabs()
        .iter()
        .find(|tab| tab.id == id)
        .cloned();
    if let Some(tab) = tab {
        super::request_topic(app, &tab.url, &tab.title);
    }
}

fn note_tab_visit(webview: &Webview, id: u64, loaded: bool) {
    let tab = webview
        .app_handle()
        .state::<AppState>()
        .registry()
        .tabs()
        .iter()
        .find(|tab| tab.id == id)
        .cloned();
    if let Some(tab) = tab {
        note_visit(webview, &tab.url, &tab.title, loaded);
    }
}
