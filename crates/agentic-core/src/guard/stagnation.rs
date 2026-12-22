use crate::screen_diff::NO_CHANGE;

pub const STAGNATION_WARN_AFTER: u32 = 3;
pub const STAGNATION_NOTICE: &str = "Screen stagnation: the screen has not changed after {count} actions in a row (tidak ada perubahan). Stop repeating the same step; take a new snapshot and choose a different element or approach.";
const COUNT_PLACEHOLDER: &str = "{count}";

pub fn is_stagnation_signal(change: &str) -> bool {
    change.trim() == NO_CHANGE
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StagnationGuard {
    streak: u32,
}

impl StagnationGuard {
    pub fn observe(&mut self, change: &str) -> Option<String> {
        if change.trim().is_empty() {
            return None;
        }
        if !is_stagnation_signal(change) {
            self.streak = 0;
            return None;
        }
        self.streak += 1;
        if self.streak < STAGNATION_WARN_AFTER {
            return None;
        }
        Some(STAGNATION_NOTICE.replace(COUNT_PLACEHOLDER, &self.streak.to_string()))
    }

    pub fn streak(&self) -> u32 {
        self.streak
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_the_no_change_marker() {
        assert!(is_stagnation_signal(NO_CHANGE));
        assert!(is_stagnation_signal(" tidak ada perubahan \n"));
        assert!(!is_stagnation_signal("+ dialog \"Masuk\""));
    }

    #[test]
    fn warns_after_consecutive_no_change() {
        let mut guard = StagnationGuard::default();
        for _ in 1..STAGNATION_WARN_AFTER {
            assert!(guard.observe(NO_CHANGE).is_none());
        }
        let notice = guard.observe(NO_CHANGE).unwrap();
        assert!(notice.contains(&STAGNATION_WARN_AFTER.to_string()));
        assert!(notice.contains("tidak ada perubahan"));
    }

    #[test]
    fn real_change_resets_the_streak() {
        let mut guard = StagnationGuard::default();
        guard.observe(NO_CHANGE);
        guard.observe(NO_CHANGE);
        assert!(guard.observe("+ dialog \"Masuk\"").is_none());
        assert_eq!(guard.streak(), 0);
    }

    #[test]
    fn empty_observation_is_ignored() {
        let mut guard = StagnationGuard::default();
        guard.observe(NO_CHANGE);
        assert!(guard.observe("").is_none());
        assert_eq!(guard.streak(), 1);
    }
}
