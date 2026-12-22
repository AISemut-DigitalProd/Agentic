use crate::memory::store::MemoryStore;
use crate::memory::target::MemoryTarget;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileEntry {
    pub index: usize,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct UserProfile {
    store: MemoryStore,
}

impl UserProfile {
    pub fn new(store: MemoryStore) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &MemoryStore {
        &self.store
    }

    pub fn entries(&self) -> Vec<ProfileEntry> {
        self.store
            .list(MemoryTarget::User)
            .into_iter()
            .enumerate()
            .map(|(index, text)| ProfileEntry { index, text })
            .collect()
    }

    pub fn char_count(&self) -> usize {
        self.store
            .list(MemoryTarget::User)
            .iter()
            .map(|entry| entry.chars().count())
            .sum()
    }

    pub fn delete(&self, index: usize) -> Result<String, String> {
        self.store.remove_at(MemoryTarget::User, index)
    }

    pub fn delete_all(&self) -> Result<(), String> {
        self.store.clear(MemoryTarget::User)
    }
}
