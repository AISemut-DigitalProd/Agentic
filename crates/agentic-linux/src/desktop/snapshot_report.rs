use std::path::Path;

use super::accessibility::{AccessibilityPort, AtspiShell, screen_marks, tree_marks};
use super::control::DesktopControl;
use super::screenshot::capture_screen;
use crate::ocr::{OcrLine, recognize};
use crate::vision::{Region, decode_png, find_regions, sample};

const SNAPSHOT_FAILED: &str = "desktop snapshot task failed";

pub async fn snapshot_report(control: &DesktopControl, shot: &Path) -> Result<String, String> {
    let area = control.session().await?.area;
    let dump = tokio::task::spawn_blocking(|| AtspiShell.dump_focused_window())
        .await
        .map_err(|_| SNAPSHOT_FAILED.to_string())?;
    if let Some(report) = tree_marks(control.marks(), dump, Some(area)) {
        return Ok(report);
    }
    let shot = capture_screen(shot).await?;
    let (lines, regions) = tokio::task::spawn_blocking(move || read_screen(&shot))
        .await
        .map_err(|_| SNAPSHOT_FAILED.to_string())?;
    Ok(screen_marks(control.marks(), Some(area), &lines, &regions))
}

fn read_screen(shot: &Path) -> (Vec<OcrLine>, Vec<Region>) {
    let lines = recognize(shot).unwrap_or_default();
    let regions = std::fs::read(shot)
        .map_err(|error| error.to_string())
        .and_then(|bytes| decode_png(&bytes))
        .map(|pixels| find_regions(&sample(&pixels)))
        .unwrap_or_default();
    (lines, regions)
}
