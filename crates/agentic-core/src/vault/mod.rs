mod backend;
mod egress;
mod file;
mod keyring_backend;
mod service;

pub use backend::SecretBackend;
pub use egress::{
    CredentialSource, EgressError, EgressPolicy, EgressSwapper, FillPlan, FillStep, LoginForm,
    PLACEHOLDER_PREFIX, ResolvedFill, VaultCredentialSource, host_of_url, placeholder_for,
};
pub use file::FileBackend;
pub use keyring_backend::{KEYRING_SERVICE, KEYRING_USER, KeyringBackend};
pub(crate) use service::keyring_allowed;
pub use service::{BACKEND_ENV, FILE_BACKEND_VALUE, Vault};
