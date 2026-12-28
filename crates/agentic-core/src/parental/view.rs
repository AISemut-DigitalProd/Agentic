use serde_json::{Value, json};

use super::quota::Access;
use super::report::DailyReport;
use super::service::ParentalService;
use super::service_parent::QueueEntry;

const STATE_OPEN: &str = "open";
const STATE_STUDY: &str = "study";
const STATE_LOCKED: &str = "locked";

impl ParentalService {
    pub fn summary_json(&self) -> Value {
        let policy = self.policy();
        json!({
            "configured": self.configured(),
            "active": self.child_active(),
            "locked": !self.unlocked(),
            "childName": policy.child_name,
        })
    }

    pub fn status_json(&self) -> Value {
        let mut status = self.summary_json();
        let policy = self.policy();
        let usage = self.ledger.usage_on(self.time().day());
        status["pending"] = json!(self.pending_count());
        status["access"] = access_json(&self.access());
        status["usedMinutes"] = json!(usage.used_minutes());
        status["extraMinutes"] = json!(usage.extra_minutes);
        let expiry = self
            .session_state()
            .session
            .as_ref()
            .map(|s| s.expires_at());
        status["sessionExpiresAt"] = json!(expiry);
        if self.unlocked() {
            status["policy"] = json!(policy);
        }
        status
    }
}

fn access_json(access: &Access) -> Value {
    match access {
        Access::Open => json!({"state": STATE_OPEN}),
        Access::StudyOnly => json!({"state": STATE_STUDY}),
        Access::Locked { message } => json!({"state": STATE_LOCKED, "message": message}),
    }
}

pub fn queue_json(entries: &[QueueEntry]) -> Value {
    let rows: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "id": entry.request.id,
                "kind": entry.request.kind,
                "detail": entry.request.detail,
                "createdAt": entry.request.created_at,
                "expiresAt": entry.request.expires_at,
                "status": entry.status,
            })
        })
        .collect();
    json!(rows)
}

pub fn report_json(report: &DailyReport) -> Value {
    json!({
        "day": report.day,
        "sites": report.sites,
        "questions": report.questions,
        "blocked": report.blocked,
        "approvalsRequested": report.approvals_requested,
        "usageMinutes": report.usage_minutes,
        "alerts": report.alerts,
        "text": report.render(),
    })
}
