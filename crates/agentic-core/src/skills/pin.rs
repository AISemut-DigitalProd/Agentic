use std::collections::HashSet;

use super::library::SkillLibrary;
use super::manage::SKILL_NOT_FOUND;
use crate::checkpoint::unix_seconds;
use crate::curator::UsageStore;

pub const SKILL_PINNED: &str = "Skill is pinned; unpin it first";

impl SkillLibrary {
    pub fn pin_skill(&self, name: &str, pinned: bool) -> Result<String, String> {
        let entry = self.find(name).ok_or(SKILL_NOT_FOUND)?;
        UsageStore::in_skills_dir(self.dir()).set_pinned(&entry.name, pinned, unix_seconds());
        Ok(entry.name)
    }

    pub fn is_pinned(&self, name: &str) -> bool {
        self.pinned_names()
            .iter()
            .any(|pinned| pinned.eq_ignore_ascii_case(name.trim()))
    }

    pub fn pinned_names(&self) -> HashSet<String> {
        UsageStore::in_skills_dir(self.dir())
            .load()
            .into_iter()
            .filter(|(_, record)| record.pinned)
            .map(|(name, _)| name)
            .collect()
    }
}
