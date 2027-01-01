mod error;
mod manage;
mod migrate;
mod migrate_copy;
pub mod multi_bot;
mod paths;
mod profile;
mod store;
mod vault;

pub use error::ProfileError;
pub use migrate::ensure_default_profile;
pub use paths::{AGENTS_DIR, ProfilePaths};
pub use profile::{AgentProfile, AgentProfileKind, MAX_ID_LEN, validate_id};
pub use store::AgentProfileStore;
pub use vault::{profile_vault, profile_vault_with};
