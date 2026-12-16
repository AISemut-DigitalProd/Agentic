mod attempt_order;
mod breaker;
mod error_kind;
mod model_spec;
mod providers;
mod reasoning;
mod route;
mod switch_mode;

pub use attempt_order::build_attempt_order;
pub use breaker::{
    CircuitBreaker, PERMANENT_COOLDOWN, TRANSIENT_COOLDOWN, TRANSIENT_FAILURE_THRESHOLD,
};
pub use error_kind::{ErrorKind, LlmError, classify_error, is_context_or_limit_error};
pub use model_spec::ModelSpec;
pub use providers::{PROVIDERS, Provider};
pub use reasoning::reasoning_effort;
pub use route::{CHARS_PER_TOKEN, MIN_CONTEXT_TOKENS, messages_need_vision, route_models};
pub use switch_mode::{RoundRobinCursor, SwitchMode};
