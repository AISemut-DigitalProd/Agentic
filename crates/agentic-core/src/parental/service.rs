use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::activity::{ActivityKind, ActivityLog};
use super::approval_queue::ApprovalQueue;
use super::audit_trail::AuditTrail;
use super::clock::LocalTime;
use super::error::ParentalError;
use super::policy::{ParentalPolicy, PolicyStore};
use super::profile::{PARENTAL_DIR, ProfileKind, ProfileStore};
use super::quota::{Access, UsageLedger};
use super::session::ParentSession;
use crate::scheduler::ClockPort;
use crate::settings::AppPaths;

const SECS_PER_MINUTE: i64 = 60;

#[derive(Default)]
pub(super) struct SessionState {
    pub(super) session: Option<ParentSession>,
    pub(super) usage_mark: Option<u64>,
    pub(super) unsaved_secs: u64,
    pub(super) lock_announced: bool,
}

pub struct ParentalService {
    pub(super) dir: PathBuf,
    pub(super) memory_dir: PathBuf,
    pub(super) profiles: ProfileStore,
    pub(super) policies: PolicyStore,
    pub(super) queue: ApprovalQueue,
    pub(super) ledger: UsageLedger,
    pub(super) activity: ActivityLog,
    pub(super) audit: AuditTrail,
    pub(super) clock: Arc<dyn ClockPort>,
    pub(super) state: Mutex<SessionState>,
    io: Mutex<()>,
}

impl ParentalService {
    pub fn open(paths: &AppPaths, clock: Arc<dyn ClockPort>) -> Self {
        let dir = paths.data_dir.join(PARENTAL_DIR);
        Self {
            memory_dir: paths.memory_dir(),
            profiles: ProfileStore::open(paths),
            policies: PolicyStore::in_dir(&dir),
            queue: ApprovalQueue::in_dir(&dir),
            ledger: UsageLedger::in_dir(&dir),
            activity: ActivityLog::in_dir(&dir),
            audit: AuditTrail::at(paths.audit_file()),
            dir,
            clock,
            state: Mutex::default(),
            io: Mutex::new(()),
        }
    }

    pub fn configured(&self) -> bool {
        self.profiles.has_pin()
    }

    pub fn child_active(&self) -> bool {
        self.expire_session();
        self.profiles.active() == ProfileKind::Child
    }

    pub fn policy(&self) -> ParentalPolicy {
        self.policies.load()
    }

    pub fn access(&self) -> Access {
        let usage = self.ledger.usage_on(self.time().day());
        self.policy().limits.evaluate(&usage, self.time())
    }

    pub(super) fn now(&self) -> u64 {
        self.clock.now_unix()
    }

    pub(super) fn time(&self) -> LocalTime {
        let offset = self.clock.utc_offset_secs() / SECS_PER_MINUTE;
        LocalTime::new(self.now(), offset as i32)
    }

    pub(super) fn exclusive(&self) -> MutexGuard<'_, ()> {
        self.io.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn session_state(&self) -> MutexGuard<'_, SessionState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn record_activity(&self, kind: ActivityKind, text: &str) {
        let _guard = self.exclusive();
        self.activity.record(kind, text, self.now()).ok();
    }

    pub(super) fn valid_session(&self) -> Result<ParentSession, ParentalError> {
        self.expire_session();
        let session = self.session_state().session.clone();
        let session = session.ok_or(ParentalError::SessionRequired)?;
        session.ensure_valid(self.now())?;
        Ok(session)
    }

    pub(super) fn unlocked(&self) -> bool {
        self.valid_session().is_ok()
    }

    fn expire_session(&self) {
        let mut state = self.session_state();
        let expired = state
            .session
            .as_ref()
            .is_some_and(|session| !session.is_valid_at(self.now()));
        if !expired {
            return;
        }
        state.session = None;
        drop(state);
        self.profiles.switch_to_child().ok();
        self.audit.decision("session-expired", true);
    }
}
