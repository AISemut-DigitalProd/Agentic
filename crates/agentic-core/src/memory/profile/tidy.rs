use super::control::UserProfile;
use super::reminder::{ProfileReminderState, ReminderPolicy};
use crate::memory::target::MemoryTarget;

const TIDY_INSTRUCTIONS: &str = "Review the user profile below. Merge duplicates, drop outdated or trivial facts, and keep it short. Reply with one entry per line, no bullets.";

pub trait ProfileTidier {
    fn tidy(&self, prompt: &str) -> Result<Vec<String>, String>;
}

pub fn tidy_prompt(entries: &[String]) -> String {
    let listed: Vec<String> = entries.iter().map(|entry| format!("- {entry}")).collect();
    format!("{TIDY_INSTRUCTIONS}\n\n{}", listed.join("\n"))
}

pub fn run_tidy_if_due(
    profile: &UserProfile,
    state: &ProfileReminderState,
    policy: &ReminderPolicy,
    tidier: &dyn ProfileTidier,
) -> Result<bool, String> {
    if !policy.is_due(state.sessions_since_tidy(), profile.char_count()) {
        return Ok(false);
    }
    let current: Vec<String> = profile.entries().into_iter().map(|e| e.text).collect();
    let tidied = tidier.tidy(&tidy_prompt(&current))?;
    profile.delete_all()?;
    for entry in tidied {
        profile.store().add(MemoryTarget::User, &entry)?;
    }
    state.reset()?;
    Ok(true)
}
