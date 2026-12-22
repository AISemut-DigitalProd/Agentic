use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::error::ParentalError;
use super::session::ParentSession;
use super::store_io::{load_json, save_json};

const QUEUE_FILE: &str = "approvals.json";
const KEPT_REQUESTS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalKind {
    Purchase,
    Download,
    SendMessage,
    PersonalData,
    OutsideAllowList,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Denied,
    Expired,
    Used,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: u64,
    pub kind: ApprovalKind,
    pub detail: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub status: ApprovalStatus,
}

impl ApprovalRequest {
    fn effective_status(&self, now: u64) -> ApprovalStatus {
        let open = matches!(
            self.status,
            ApprovalStatus::Pending | ApprovalStatus::Approved
        );
        if open && now >= self.expires_at {
            return ApprovalStatus::Expired;
        }
        self.status
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct QueueFile {
    next_id: u64,
    requests: Vec<ApprovalRequest>,
}

#[derive(Debug, Clone)]
pub struct ApprovalQueue {
    file: PathBuf,
}

impl ApprovalQueue {
    pub fn in_dir(dir: &Path) -> Self {
        Self {
            file: dir.join(QUEUE_FILE),
        }
    }

    pub fn submit(
        &self,
        kind: ApprovalKind,
        detail: &str,
        now: u64,
        ttl_secs: u64,
    ) -> Result<u64, ParentalError> {
        let mut queue: QueueFile = load_json(&self.file);
        queue.next_id += 1;
        let id = queue.next_id;
        queue.requests.push(ApprovalRequest {
            id,
            kind,
            detail: detail.to_string(),
            created_at: now,
            expires_at: now + ttl_secs,
            status: ApprovalStatus::Pending,
        });
        let excess = queue.requests.len().saturating_sub(KEPT_REQUESTS);
        queue.requests.drain(..excess);
        save_json(&self.file, &queue)?;
        Ok(id)
    }

    pub fn status(&self, id: u64, now: u64) -> Option<ApprovalStatus> {
        self.find(id).map(|request| request.effective_status(now))
    }

    pub fn pending(&self, now: u64) -> Vec<ApprovalRequest> {
        self.all()
            .into_iter()
            .filter(|request| request.effective_status(now) == ApprovalStatus::Pending)
            .collect()
    }

    pub fn all(&self) -> Vec<ApprovalRequest> {
        load_json::<QueueFile>(&self.file).requests
    }

    pub fn resolve(
        &self,
        session: &ParentSession,
        now: u64,
        id: u64,
        approve: bool,
    ) -> Result<(), ParentalError> {
        session.ensure_valid(now)?;
        let target = if approve {
            ApprovalStatus::Approved
        } else {
            ApprovalStatus::Denied
        };
        self.transition(id, now, ApprovalStatus::Pending, target)
    }

    pub fn consume(&self, id: u64, now: u64) -> Result<bool, ParentalError> {
        match self.transition(id, now, ApprovalStatus::Approved, ApprovalStatus::Used) {
            Ok(()) => Ok(true),
            Err(ParentalError::NotFound) => Ok(false),
            Err(other) => Err(other),
        }
    }

    fn find(&self, id: u64) -> Option<ApprovalRequest> {
        self.all().into_iter().find(|request| request.id == id)
    }

    fn transition(
        &self,
        id: u64,
        now: u64,
        from: ApprovalStatus,
        to: ApprovalStatus,
    ) -> Result<(), ParentalError> {
        let mut queue: QueueFile = load_json(&self.file);
        let request = queue
            .requests
            .iter_mut()
            .find(|request| request.id == id && request.effective_status(now) == from)
            .ok_or(ParentalError::NotFound)?;
        request.status = to;
        save_json(&self.file, &queue)
    }
}
