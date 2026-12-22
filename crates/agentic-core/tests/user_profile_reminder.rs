use std::cell::RefCell;

use agentic_core::memory::profile::{
    ProfileReminderState, ProfileTidier, ReminderPolicy, SESSIONS_BETWEEN_TIDY, UserProfile,
    run_tidy_if_due, tidy_prompt,
};
use agentic_core::memory::{MemoryStore, MemoryTarget, USER_CHAR_BUDGET};
use tempfile::TempDir;

struct FakeTidier {
    prompts: RefCell<Vec<String>>,
    reply: Vec<String>,
}

impl ProfileTidier for FakeTidier {
    fn tidy(&self, prompt: &str) -> Result<Vec<String>, String> {
        self.prompts.borrow_mut().push(prompt.to_string());
        Ok(self.reply.clone())
    }
}

fn fake_tidier() -> FakeTidier {
    FakeTidier {
        prompts: RefCell::new(Vec::new()),
        reply: vec!["Prefers short answers".to_string()],
    }
}

fn seeded_profile(dir: &TempDir) -> UserProfile {
    let store = MemoryStore::at(dir.path().to_path_buf());
    store.add(MemoryTarget::User, "Likes coffee").unwrap();
    store.add(MemoryTarget::User, "Likes coffee a lot").unwrap();
    UserProfile::new(store)
}

#[test]
fn reminder_is_not_due_for_a_fresh_small_profile() {
    let policy = ReminderPolicy::default();
    assert!(!policy.is_due(1, 50));
    assert!(!policy.is_due(SESSIONS_BETWEEN_TIDY, 0));
}

#[test]
fn reminder_is_due_after_enough_sessions() {
    let policy = ReminderPolicy::default();
    assert!(policy.is_due(SESSIONS_BETWEEN_TIDY, 50));
}

#[test]
fn reminder_is_due_when_profile_is_large() {
    let policy = ReminderPolicy::default();
    assert!(policy.is_due(0, USER_CHAR_BUDGET));
}

#[test]
fn tidy_runs_only_when_due_and_resets_the_counter() {
    let dir = TempDir::new().unwrap();
    let profile = seeded_profile(&dir);
    let state = ProfileReminderState::in_dir(dir.path());
    let policy = ReminderPolicy::default();
    let tidier = fake_tidier();

    assert!(!run_tidy_if_due(&profile, &state, &policy, &tidier).unwrap());
    assert!(tidier.prompts.borrow().is_empty());

    for _ in 0..SESSIONS_BETWEEN_TIDY {
        state.record_session().unwrap();
    }
    assert!(run_tidy_if_due(&profile, &state, &policy, &tidier).unwrap());
    assert_eq!(state.sessions_since_tidy(), 0);
    let texts: Vec<String> = profile.entries().into_iter().map(|e| e.text).collect();
    assert_eq!(texts, tidier.reply);
}

#[test]
fn tidy_prompt_lists_every_entry() {
    let prompt = tidy_prompt(&["one".to_string(), "two".to_string()]);
    assert!(prompt.contains("- one"));
    assert!(prompt.contains("- two"));
}
