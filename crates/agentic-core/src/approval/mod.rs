mod consent_spec;
mod hosts;
mod risk;

pub use consent_spec::{ConsentSpec, HostSource, consent_spec};
pub use hosts::{cacheable, can_remember, is_sensitive_host, valid_host};
pub use risk::{Risk, is_destructive, page_action_risk};
