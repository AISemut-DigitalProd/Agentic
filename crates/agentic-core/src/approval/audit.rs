use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::risk::Risk;
use crate::diagnostics::{log_ai_error, path_error};

pub const AUDIT_LOG_STAGE: &str = "approval.audit";
pub const AUDIT_MAX_BYTES: u64 = 1024 * 1024;
pub const AUDIT_TAIL_BYTES: u64 = 128 * 1024;
const AUDIT_MODE: u32 = 0o600;
const GROUP_OTHER_BITS: u32 = 0o077;
const AUDIT_LOCK_POISONED: &str = "audit lock poisoned";

static AUDIT_WRITE: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditEntry<'a> {
    pub tool: &'a str,
    pub risk: Risk,
    pub approved: bool,
    pub ok: bool,
    pub elapsed: Duration,
}

#[derive(Debug, Clone, Default)]
pub struct AuditLog {
    path: Option<PathBuf>,
}

impl AuditLog {
    pub fn at(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    pub fn record(&self, entry: AuditEntry<'_>) {
        let Some(path) = &self.path else {
            return;
        };
        let Ok(_guard) = AUDIT_WRITE.lock() else {
            log_ai_error(AUDIT_LOG_STAGE, AUDIT_LOCK_POISONED);
            return;
        };
        let mut file = match open_private(path) {
            Ok(file) => file,
            Err(error) => {
                log_ai_error(AUDIT_LOG_STAGE, &path_error(path, &error));
                return;
            }
        };
        if let Err(error) = writeln!(file, "{}", line(entry)) {
            log_ai_error(AUDIT_LOG_STAGE, &path_error(path, &error));
        }
    }

    pub fn tail(&self, limit: usize) -> Vec<Value> {
        let Some(text) = self.path.as_ref().and_then(|path| read_tail(path).ok()) else {
            return Vec::new();
        };
        text.lines()
            .rev()
            .filter_map(|row| serde_json::from_str::<Value>(row).ok())
            .take(limit)
            .collect()
    }
}

fn read_tail(path: &PathBuf) -> io::Result<String> {
    let mut file = File::open(path)?;
    let start = file.metadata()?.len().saturating_sub(AUDIT_TAIL_BYTES);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if start == 0 {
        return Ok(text);
    }
    Ok(text
        .split_once('\n')
        .map(|(_, rest)| rest.to_string())
        .unwrap_or_default())
}

fn open_private(path: &PathBuf) -> io::Result<File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(AUDIT_MODE)
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata.permissions().mode() & GROUP_OTHER_BITS != 0 {
        file.set_permissions(Permissions::from_mode(AUDIT_MODE))?;
    }
    if metadata.len() > AUDIT_MAX_BYTES {
        file.set_len(0)?;
    }
    Ok(file)
}

fn line(entry: AuditEntry<'_>) -> serde_json::Value {
    let at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    json!({
        "at": at,
        "tool": entry.tool,
        "risk": entry.risk.label(),
        "approved": entry.approved,
        "ok": entry.ok,
        "ms": entry.elapsed.as_millis() as u64,
    })
}
