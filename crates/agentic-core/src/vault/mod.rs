mod backend;
mod egress;
mod file;
mod generation;
mod keyring_backend;
mod service;

pub use backend::SecretBackend;
pub use egress::{
    CachedVaultSource, CredentialSource, EgressError, EgressHub, EgressPolicy, EgressPolicyStore,
    EgressSwapper, FillPlan, FillStep, LoginForm, PLACEHOLDER_PREFIX, ResolvedFill,
    VaultCredentialSource, guarded_cached_web_extract, guarded_report, guarded_web_extract,
    host_of_url, placeholder_for, secret_variants,
};
pub use file::FileBackend;
pub use generation::current as vault_generation;
pub use keyring_backend::{KEYRING_SERVICE, KEYRING_USER, KeyringBackend};
pub(crate) use service::keyring_allowed;
pub use service::{BACKEND_ENV, FILE_BACKEND_VALUE, Vault};
