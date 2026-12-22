use super::store::MemoryStore;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FrozenMemory {
    block: String,
}

impl FrozenMemory {
    pub fn capture(store: &MemoryStore) -> Self {
        Self {
            block: store.prompt_block(),
        }
    }

    pub fn block(&self) -> &str {
        &self.block
    }
}
