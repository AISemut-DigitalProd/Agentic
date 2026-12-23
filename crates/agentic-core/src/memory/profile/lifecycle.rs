use std::path::Path;

use super::consent::ProfileConsent;
use super::control::UserProfile;
use super::dedupe_tidier::DedupeTidier;
use super::learner::learn_from_visits;
use super::reminder::{ProfileReminderState, ReminderPolicy};
use super::tidy::run_tidy_if_due;
use crate::memory::store::MemoryStore;
use crate::memory::visit_history::VisitHistory;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SessionReport {
    pub learned: usize,
    pub tidied: bool,
}

#[derive(Debug, Clone)]
pub struct ProfileLifecycle {
    consent: ProfileConsent,
    state: ProfileReminderState,
    profile: UserProfile,
    history: VisitHistory,
    policy: ReminderPolicy,
}

impl ProfileLifecycle {
    pub fn in_dir(dir: &Path) -> Self {
        let store = MemoryStore::at(dir.to_path_buf());
        Self {
            consent: ProfileConsent::in_dir(dir),
            state: ProfileReminderState::in_dir(dir),
            history: store.visit_history(),
            profile: UserProfile::new(store),
            policy: ReminderPolicy::default(),
        }
    }

    pub fn consent(&self) -> &ProfileConsent {
        &self.consent
    }

    pub fn profile(&self) -> &UserProfile {
        &self.profile
    }

    pub fn tidy_is_due(&self) -> bool {
        self.policy
            .is_due(self.state.sessions_since_tidy(), self.profile.char_count())
    }

    pub fn sessions_since_tidy(&self) -> u32 {
        self.state.sessions_since_tidy()
    }

    pub fn start_session(&self) -> Result<SessionReport, String> {
        Ok(SessionReport {
            learned: 0,
            tidied: self.tidy_if_due()?,
        })
    }

    pub fn end_session(&self) -> Result<SessionReport, String> {
        self.state.record_session()?;
        let learned = learn_from_visits(&self.consent, &self.history, self.profile.store())?;
        Ok(SessionReport {
            learned,
            tidied: false,
        })
    }

    pub fn tidy_now(&self) -> Result<(), String> {
        let forced = ReminderPolicy {
            sessions_between_tidy: 0,
            ..self.policy
        };
        let tidier = self.tidier();
        run_tidy_if_due(&self.profile, &self.state, &forced, &tidier).map(|_| ())
    }

    fn tidy_if_due(&self) -> Result<bool, String> {
        let tidier = self.tidier();
        run_tidy_if_due(&self.profile, &self.state, &self.policy, &tidier)
    }

    fn tidier(&self) -> DedupeTidier {
        DedupeTidier {
            max_chars: self.policy.size_limit_chars,
        }
    }
}
