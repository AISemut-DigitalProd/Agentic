use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use agentic_core::checkpoint::{ExportSelection, export_for_paths};
use agentic_core::settings::home_dir;
use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use super::panel_ui::emit;
use crate::state::AppState;

const EXPORT_OP: &str = "exportTrajectory";
const EXPORT_EVENT: &str = "trajectoryExport";
const OUT_KEY: &str = "out";
const SESSION_KEY: &str = "session";
const FORCE_KEY: &str = "force";
const SCREENSHOTS_KEY: &str = "screenshots";
const MESSAGE_IMAGES_KEY: &str = "messageImages";
const MISSING_OUT: &str = "Isi lokasi berkas dulu.";
const ALREADY_EXISTS: &str =
    "Berkas sudah ada. Pilih nama lain atau aktifkan \"Timpa berkas yang sudah ada\".";
const NOT_FOUND: &str = "Folder tujuan tidak ditemukan.";
const PERMISSION_DENIED: &str = "Tidak punya izin menulis ke lokasi itu.";
const EXPORT_FAILED_PREFIX: &str = "Ekspor gagal: ";

pub fn handle(app: &AppHandle, op: &str, payload: &Value) -> bool {
    if op != EXPORT_OP {
        return false;
    }
    emit(app, EXPORT_EVENT, export(app, payload));
    true
}

fn export(app: &AppHandle, payload: &Value) -> Value {
    let Some(out) = payload[OUT_KEY].as_str().filter(|out| !out.is_empty()) else {
        return json!({"ok": false, "error": MISSING_OUT});
    };
    let selection = ExportSelection {
        session: payload[SESSION_KEY].as_str(),
        include_screenshots: payload[SCREENSHOTS_KEY].as_bool().unwrap_or(false),
        include_message_images: payload[MESSAGE_IMAGES_KEY].as_bool().unwrap_or(false),
        overwrite: payload[FORCE_KEY].as_bool().unwrap_or(false),
    };
    let paths = app.state::<AppState>().paths.clone();
    match export_for_paths(&paths, &selection, &output_path(out)) {
        Ok(report) => json!({"ok": true, "report": report}),
        Err(error) => json!({"ok": false, "error": error_text(&error)}),
    }
}

fn output_path(out: &str) -> PathBuf {
    let path = Path::new(out);
    if path.is_absolute() {
        return path.to_path_buf();
    }
    home_dir().join(path)
}

fn error_text(error: &io::Error) -> String {
    match error.kind() {
        ErrorKind::AlreadyExists => ALREADY_EXISTS.to_string(),
        ErrorKind::NotFound => NOT_FOUND.to_string(),
        ErrorKind::PermissionDenied => PERMISSION_DENIED.to_string(),
        _ => format!("{EXPORT_FAILED_PREFIX}{error}"),
    }
}
