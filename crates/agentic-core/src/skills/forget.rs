use super::ledger::save_ledger;
use super::library::SkillLibrary;
use crate::curator::UsageStore;

impl SkillLibrary {
    pub fn forget_stats(&self, name: &str) {
        let mut ledger = self.ledger();
        if ledger.remove(name).is_some() {
            save_ledger(self.ledger_path(), &ledger);
        }
        let usage_store = UsageStore::in_skills_dir(self.dir());
        let mut usage = usage_store.load();
        if usage.remove(name).is_some() {
            usage_store.save(&usage);
        }
    }
}
