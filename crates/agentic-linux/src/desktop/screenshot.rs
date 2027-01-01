use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "linux")]
use ashpd::desktop::ResponseError;
#[cfg(target_os = "linux")]
use ashpd::desktop::screenshot::Screenshot;
#[cfg(target_os = "linux")]
use url::Url;

pub const SCREENSHOT_DECLINED: &str = "GNOME screenshot permission was declined. Ask the user to allow AISemut_Agentic to take screenshots, then retry.";
#[cfg(target_os = "linux")]
const SCREENSHOT_FAILED: &str = "GNOME screenshot portal failed";
#[cfg(target_os = "linux")]
const NOT_A_FILE: &str = "GNOME screenshot portal returned a non-file URI";

#[cfg(target_os = "linux")]
pub async fn capture_screen(target: &Path) -> Result<PathBuf, String> {
    let shot = match request_screenshot(false).await {
        Err(error) if error != SCREENSHOT_DECLINED => request_screenshot(true)
            .await
            .map_err(|retry| format!("{retry} (silent capture: {error})"))?,
        other => other?,
    };
    let source = Url::parse(shot.uri().as_str())
        .ok()
        .and_then(|uri| uri.to_file_path().ok())
        .ok_or(NOT_A_FILE)?;
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    if fs::rename(&source, target).is_err() {
        fs::copy(&source, target).map_err(|error| error.to_string())?;
        let _ = fs::remove_file(&source);
    }
    Ok(target.to_path_buf())
}

#[cfg(target_os = "macos")]
pub async fn capture_screen(target: &Path) -> Result<PathBuf, String> {
    if let Some(dir) = target.parent() {
        fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    let output = tokio::process::Command::new("screencapture")
        .arg("-x")
        .arg(target)
        .output()
        .await
        .map_err(|error| format!("screencapture failed: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "macOS screenshot failed (check Screen Recording permission): {}",
            stderr.trim()
        ));
    }
    Ok(target.to_path_buf())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub async fn capture_screen(_target: &Path) -> Result<PathBuf, String> {
    Err("Screen capture is not implemented on this operating system.".to_string())
}

#[cfg(target_os = "linux")]
async fn request_screenshot(interactive: bool) -> Result<Screenshot, String> {
    Screenshot::request()
        .interactive(interactive)
        .modal(false)
        .send()
        .await
        .map_err(screenshot_error)?
        .response()
        .map_err(screenshot_error)
}

#[cfg(target_os = "linux")]
fn screenshot_error(error: ashpd::Error) -> String {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => SCREENSHOT_DECLINED.to_string(),
        other => format!("{SCREENSHOT_FAILED}: {other}"),
    }
}
