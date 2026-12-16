use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::risk::Risk;

pub const AUDIT_MAX_BYTES: u64 = 1024 * 1024;
const AUDIT_MODE: u32 = 0o600;
const GROUP_OTHER_BITS: u32 = 0o077;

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
            return;
        };
        if let Ok(mut file) = open_private(path) {
            let _ = writeln!(file, "{}", line(entry));
        }
    }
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
