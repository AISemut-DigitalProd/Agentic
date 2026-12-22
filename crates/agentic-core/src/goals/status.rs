use super::types::{Goal, GoalStatus};

impl Goal {
    pub fn derived_status(&self) -> GoalStatus {
        match self.status {
            GoalStatus::Archived => GoalStatus::Archived,
            _ if self.is_finished() => GoalStatus::Completed,
            _ => GoalStatus::Active,
        }
    }

    pub(super) fn refresh_status(&mut self) {
        self.status = self.derived_status();
    }
}
