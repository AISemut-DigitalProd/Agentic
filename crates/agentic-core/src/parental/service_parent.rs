use serde_json::Value;

use super::approval_queue::{ApprovalRequest, ApprovalStatus};
use super::error::ParentalError;
use super::policy::ParentalPolicy;
use super::policy_patch::apply_patch;
use super::report::{DailyReport, build_report};
use super::service::ParentalService;
use crate::memory::MemoryStore;

const AREA_SETUP: &str = "setup";
const AREA_UNLOCK: &str = "unlock";
const AREA_LOCK: &str = "lock";
const AREA_POLICY: &str = "policy";
const AREA_DECIDE: &str = "decide";
const AREA_REPORT: &str = "report";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    pub request: ApprovalRequest,
    pub status: ApprovalStatus,
}

impl ParentalService {
    pub fn setup(&self, pin: &str) -> Result<(), ParentalError> {
        let _guard = self.exclusive();
        self.profiles.set_initial_pin(pin)?;
        self.open_session(pin, AREA_SETUP)
    }

    pub fn unlock(&self, pin: &str) -> Result<(), ParentalError> {
        let _guard = self.exclusive();
        self.open_session(pin, AREA_UNLOCK)
    }

    pub fn lock(&self) -> Result<(), ParentalError> {
        let _guard = self.exclusive();
        self.session_state().session = None;
        self.profiles.switch_to_child()?;
        self.audit.decision(AREA_LOCK, true);
        Ok(())
    }

    pub fn save_policy(&self, patch: &Value) -> Result<ParentalPolicy, ParentalError> {
        let session = self.valid_session()?;
        let _guard = self.exclusive();
        let updated = apply_patch(&self.policies.load(), patch)?;
        let result = self
            .policies
            .update(&session, self.now(), |policy| *policy = updated);
        self.record_outcome(AREA_POLICY, result.is_ok());
        result
    }

    pub fn queue(&self) -> Result<Vec<QueueEntry>, ParentalError> {
        self.valid_session()?;
        let now = self.now();
        Ok(self
            .queue
            .all()
            .into_iter()
            .rev()
            .map(|request| QueueEntry {
                status: self.queue.status(request.id, now).unwrap_or(request.status),
                request,
            })
            .collect())
    }

    pub fn pending_count(&self) -> usize {
        self.queue.pending(self.now()).len()
    }

    pub fn decide(&self, id: u64, allow: bool) -> Result<(), ParentalError> {
        let session = self.valid_session()?;
        let _guard = self.exclusive();
        let result = self.queue.resolve(&session, self.now(), id, allow);
        match result {
            Ok(()) => self.audit.decision(AREA_DECIDE, allow),
            Err(_) => self.audit.failed(AREA_DECIDE),
        }
        result
    }

    pub fn report(&self, day: Option<u64>) -> Result<DailyReport, ParentalError> {
        self.valid_session()?;
        self.audit.decision(AREA_REPORT, true);
        Ok(self.build_report_for(day))
    }

    pub(super) fn build_report_for(&self, day: Option<u64>) -> DailyReport {
        let visits = MemoryStore::at(self.memory_dir.clone()).visit_history();
        let mut time = self.time();
        if let Some(day) = day {
            time.now = self.noon_of(day);
        }
        build_report(&visits, &self.activity, &self.ledger, time)
    }

    fn open_session(&self, pin: &str, area: &str) -> Result<(), ParentalError> {
        match self.profiles.switch_to_parent(pin, self.now()) {
            Ok(session) => {
                self.session_state().session = Some(session);
                self.audit.decision(area, true);
                Ok(())
            }
            Err(error) => {
                self.audit.failed(area);
                Err(error)
            }
        }
    }

    pub(super) fn record_outcome(&self, area: &str, ok: bool) {
        if ok {
            self.audit.decision(area, true);
            return;
        }
        self.audit.failed(area);
    }
}
