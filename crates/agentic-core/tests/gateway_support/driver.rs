use std::sync::Mutex;

use agentic_core::gateway::service::{AgentDriver, RunStatus, Submission};

pub struct FakeDriver {
    pub submitted: Mutex<Vec<String>>,
    pub status: Mutex<RunStatus>,
    pub answer: Mutex<Option<String>>,
    pub decisions: Mutex<Vec<bool>>,
    pub submission: Mutex<Submission>,
}

impl Default for FakeDriver {
    fn default() -> Self {
        Self {
            submitted: Mutex::default(),
            status: Mutex::new(RunStatus::Idle),
            answer: Mutex::default(),
            decisions: Mutex::default(),
            submission: Mutex::new(Submission::Accepted),
        }
    }
}

impl FakeDriver {
    pub fn set_status(&self, status: RunStatus) {
        *self.status.lock().unwrap() = status;
    }

    pub fn set_answer(&self, answer: &str) {
        *self.answer.lock().unwrap() = Some(answer.into());
    }

    pub fn submitted(&self) -> Vec<String> {
        self.submitted.lock().unwrap().clone()
    }

    pub fn decisions(&self) -> Vec<bool> {
        self.decisions.lock().unwrap().clone()
    }
}

impl AgentDriver for FakeDriver {
    fn submit(&self, text: &str) -> Submission {
        self.submitted.lock().unwrap().push(text.into());
        *self.submission.lock().unwrap()
    }

    fn status(&self) -> RunStatus {
        self.status.lock().unwrap().clone()
    }

    fn take_answer(&self) -> Option<String> {
        self.answer.lock().unwrap().take()
    }

    fn allow(&self) {
        self.decisions.lock().unwrap().push(true);
    }

    fn deny(&self) {
        self.decisions.lock().unwrap().push(false);
    }
}
