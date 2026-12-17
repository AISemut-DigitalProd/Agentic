use std::fs;
use std::path::{Path, PathBuf};

use ashpd::desktop::ResponseError;
use ashpd::desktop::screenshot::Screenshot;
use url::Url;

pub const SCREENSHOT_DECLINED: &str = "GNOME screenshot permission was declined. Ask the user to allow AISemut_Agentic to take screenshots, then retry.";
const SCREENSHOT_FAILED: &str = "GNOME screenshot portal failed";
const NOT_A_FILE: &str = "GNOME screenshot portal returned a non-file URI";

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

fn screenshot_error(error: ashpd::Error) -> String {
    match error {
        ashpd::Error::Response(ResponseError::Cancelled) => SCREENSHOT_DECLINED.to_string(),
        other => format!("{SCREENSHOT_FAILED}: {other}"),
    }
}
