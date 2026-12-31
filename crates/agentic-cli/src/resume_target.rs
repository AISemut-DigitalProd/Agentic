use std::path::PathBuf;

use agentic_core::checkpoint::RunStore;

pub const NO_RUN_TO_RESUME: &str = "no saved run to resume: ";
pub const LATEST_LABEL: &str = "latest";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResumeTarget {
    Latest,
    Id(String),
    Fork(String),
}

impl ResumeTarget {
    pub fn label(&self) -> &str {
        match self {
            ResumeTarget::Latest => LATEST_LABEL,
            ResumeTarget::Id(id) | ResumeTarget::Fork(id) => id,
        }
    }

    pub fn resolve(&self, store: &RunStore) -> Option<PathBuf> {
        match self {
            ResumeTarget::Latest => store.latest(),
            ResumeTarget::Id(id) | ResumeTarget::Fork(id) => store.path_for_id(id),
        }
    }
}
