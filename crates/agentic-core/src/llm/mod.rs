mod breaker;
mod error_kind;
mod model_spec;
mod providers;
mod reasoning;

pub use breaker::{
    CircuitBreaker, PERMANENT_COOLDOWN, TRANSIENT_COOLDOWN, TRANSIENT_FAILURE_THRESHOLD,
};
pub use error_kind::{ErrorKind, LlmError, classify_error, is_context_or_limit_error};
pub use model_spec::ModelSpec;
pub use providers::{PROVIDERS, Provider};
pub use reasoning::reasoning_effort;
