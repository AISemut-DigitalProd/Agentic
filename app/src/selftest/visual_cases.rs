use std::path::Path;

use agentic_core::agent::Observation;
use serde_json::json;
use tauri::{AppHandle, Webview};

use super::Report;
use super::action_cases::{check, open_actions_fixture};
use super::executor_driver::ExecutorDriver;
use crate::bridge::{eval, snapshot_jpeg};

const PNG_MAGIC: [u8; 4] = [0x89, b'P', b'N', b'G'];
const JPEG_MAGIC: [u8; 2] = [0xFF, 0xD8];
const SAVED_PREFIX: &str = "Screenshot saved to ";
const SAVED_SUFFIX: &str = " (no vision model";
const JPEG_DATA_URL: &str = "data:image/jpeg;base64,";
const CANVAS_CENTER: (u32, u32) = (250, 150);
const CANVAS_LABEL: &str = "TAP";
const OCR_SLACK: i64 = 30;
const RED_CIRCLE: &str = "- red circle center (";
const TARGET_CENTER: i64 = 50;
const MAP_SLACK: i64 = 12;

pub async fn run(app: &AppHandle, report: &mut Report) {
    let webview = match open_actions_fixture(app).await {
        Ok(webview) => webview,
        Err(error) => return report.record("visual_setup", Err(error)),
    };
    report.record("screenshot_writes_png", screenshot(app).await);
    report.record("snapshot_jpeg_has_magic", jpeg(&webview).await);
    report.record(
        "c17_inspect_visual_then_click_xy",
        inspect_then_click(app, &webview).await,
    );
    report.record(
        "c17_c26_ocr_without_vision_then_click_xy",
        ocr_then_click(app, &webview).await,
    );
    report.record(
        "c17_visual_map_without_vision_then_click_xy",
        map_then_click(app, &webview).await,
    );
}

async fn map_then_click(app: &AppHandle, webview: &Webview) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    let mut driver = ExecutorDriver::with_vision(app, false);
    let question = json!({"action": "inspect_visual", "question": "Where is the red circle?"});
    let observation = driver.complete(&question).await?;
    let line = observation
        .text
        .lines()
        .find(|line| line.starts_with(RED_CIRCLE))
        .ok_or_else(|| format!("no red circle in {:?}", observation.text))?;
    let (x, y) = ocr_center(&line[RED_CIRCLE.len() - 1..], "")
        .ok_or_else(|| format!("no center in {line}"))?;
    driver
        .complete(&json!({"action": "click_xy", "x": x, "y": y}))
        .await?;
    let clicks = eval(webview, "JSON.stringify(window.targetClicks)").await?;
    let hit = clicks
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<(i64, i64)>>(text).ok())
        .is_some_and(|clicks| {
            clicks.len() == 1
                && (clicks[0].0 - TARGET_CENTER).abs() <= MAP_SLACK
                && (clicks[0].1 - TARGET_CENTER).abs() <= MAP_SLACK
        });
    check(hit, &format!("target clicks {clicks} from map ({x},{y})"))
}

async fn ocr_then_click(app: &AppHandle, webview: &Webview) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    let mut driver = ExecutorDriver::with_vision(app, false);
    let question = json!({"action": "inspect_visual", "question": "Where is TAP?"});
    let observation = driver.complete(&question).await?;
    check(
        observation.attachments.is_empty(),
        "OCR fallback attached an image",
    )?;
    let (x, y) = ocr_center(&observation.text, CANVAS_LABEL)
        .ok_or_else(|| format!("no {CANVAS_LABEL} in {:?}", observation.text))?;
    driver
        .complete(&json!({"action": "click_xy", "x": x, "y": y}))
        .await?;
    let clicks = eval(webview, "JSON.stringify(window.canvasClicks)").await?;
    let hit = clicks
        .as_str()
        .and_then(|text| serde_json::from_str::<Vec<(i64, i64)>>(text).ok())
        .is_some_and(|clicks| {
            clicks.len() == 1
                && (clicks[0].0 - 50).abs() <= OCR_SLACK
                && (clicks[0].1 - 50).abs() <= OCR_SLACK
        });
    check(hit, &format!("canvas clicks {clicks} from OCR ({x},{y})"))
}

fn ocr_center(text: &str, label: &str) -> Option<(i64, i64)> {
    let line = text
        .lines()
        .find(|line| line.starts_with('(') && line.contains(label))?;
    let inner = line.strip_prefix('(')?.split(')').next()?;
    let (x, y) = inner.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}

async fn screenshot(app: &AppHandle) -> Result<(), String> {
    let mut driver = ExecutorDriver::new(app);
    let observation = driver.complete(&json!({"action": "screenshot"})).await?;
    check(observation.verified, "screenshot not verified")?;
    let path = saved_path(&observation)?;
    let bytes = std::fs::read(Path::new(&path)).map_err(|e| e.to_string())?;
    check(bytes.starts_with(&PNG_MAGIC), "file is not a PNG")
}

fn saved_path(observation: &Observation) -> Result<String, String> {
    observation
        .text
        .strip_prefix(SAVED_PREFIX)
        .and_then(|rest| rest.split(SAVED_SUFFIX).next())
        .map(str::to_string)
        .ok_or_else(|| format!("unexpected text {:?}", observation.text))
}

async fn jpeg(webview: &Webview) -> Result<(), String> {
    let bytes = snapshot_jpeg(webview).await?;
    check(bytes.starts_with(&JPEG_MAGIC), "snapshot is not a JPEG")
}

async fn inspect_then_click(app: &AppHandle, webview: &Webview) -> Result<(), String> {
    eval(webview, "window.resetFixture()").await?;
    let mut driver = ExecutorDriver::with_vision(app, true);
    let question = json!({"action": "inspect_visual", "question": "Di mana kanvas?"});
    let observation = driver.complete(&question).await?;
    let url = observation
        .attachments
        .first()
        .map(|a| a["image_url"]["url"].clone());
    let has_jpeg = url
        .as_ref()
        .and_then(|u| u.as_str())
        .is_some_and(|u| u.starts_with(JPEG_DATA_URL));
    check(has_jpeg && observation.verified, "no JPEG attachment")?;
    let (x, y) = CANVAS_CENTER;
    driver
        .complete(&json!({"action": "click_xy", "x": x, "y": y}))
        .await?;
    let clicks = eval(webview, "JSON.stringify(window.canvasClicks)").await?;
    check(
        clicks == json!("[[50,50]]"),
        &format!("canvas clicks {clicks}"),
    )
}
