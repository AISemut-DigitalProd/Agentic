use std::path::PathBuf;
use std::time::Duration;

use crate::approval::{AuditEntry, AuditLog, Risk};

const TOOL_PREFIX: &str = "parental";

#[derive(Debug, Clone)]
pub(super) struct AuditTrail {
    log: AuditLog,
}

impl AuditTrail {
    pub(super) fn at(path: PathBuf) -> Self {
        Self {
            log: AuditLog::at(path),
        }
    }

    pub(super) fn blocked(&self, area: &str) {
        self.write(area, Risk::Read, false, true);
    }

    pub(super) fn decision(&self, area: &str, approved: bool) {
        self.write(area, Risk::Write, approved, true);
    }

    pub(super) fn failed(&self, area: &str) {
        self.write(area, Risk::Write, false, false);
    }

    fn write(&self, area: &str, risk: Risk, approved: bool, ok: bool) {
        let tool = format!("{TOOL_PREFIX}.{area}");
        self.log.record(AuditEntry {
            tool: &tool,
            risk,
            approved,
            ok,
            elapsed: Duration::ZERO,
        });
    }
}
