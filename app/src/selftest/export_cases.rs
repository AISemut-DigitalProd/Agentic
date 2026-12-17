use serde_json::json;
use tauri::AppHandle;

use super::Report;
use super::action_cases::{check, open_actions_fixture};
use super::executor_driver::ExecutorDriver;

const PDF_MAGIC: &[u8] = b"%PDF";
const PNG_MAGIC: [u8; 4] = [0x89, b'P', b'N', b'G'];

pub async fn run(app: &AppHandle, report: &mut Report) {
    if let Err(error) = open_actions_fixture(app).await {
        return report.record("export_setup", Err(error));
    }
    report.record(
        "export_pdf_writes_pdf",
        export(app, "export_pdf", "export_pdf OK: ", PDF_MAGIC).await,
    );
    report.record(
        "export_image_writes_png",
        export(app, "export_image", "export_image OK: ", &PNG_MAGIC).await,
    );
}

async fn export(app: &AppHandle, action: &str, prefix: &str, magic: &[u8]) -> Result<(), String> {
    let mut driver = ExecutorDriver::new(app);
    let observation = driver
        .complete(&json!({"action": action, "name": "Self Test Page"}))
        .await?;
    let path = observation
        .text
        .strip_prefix(prefix)
        .ok_or_else(|| format!("unexpected {:?}", observation.text))?;
    check(
        path.contains("Self-Test-Page-"),
        "artifact name not slugged",
    )?;
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    check(
        bytes.starts_with(magic),
        &format!("{path} has the wrong format"),
    )
}
