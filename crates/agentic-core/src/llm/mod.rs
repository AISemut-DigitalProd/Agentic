mod attempt_order;
mod breaker;
mod chat_reply;
mod chunk;
mod error_kind;
mod model_spec;
mod payload;
mod providers;
mod reasoning;
mod route;
mod sse_accumulator;
mod switch_mode;
mod tool_call_parse;

pub use attempt_order::build_attempt_order;
pub use breaker::{
    CircuitBreaker, PERMANENT_COOLDOWN, TRANSIENT_COOLDOWN, TRANSIENT_FAILURE_THRESHOLD,
};
pub use chat_reply::{ChatReply, ToolCall};
pub use chunk::Chunk;
pub use error_kind::{ErrorKind, LlmError, classify_error, is_context_or_limit_error};
pub use model_spec::ModelSpec;
pub use payload::{TEMPERATURE, TOOL_CHOICE_AUTO, build_payload};
pub use providers::{PROVIDERS, Provider};
pub use reasoning::reasoning_effort;
pub use route::{CHARS_PER_TOKEN, MIN_CONTEXT_TOKENS, messages_need_vision, route_models};
pub use sse_accumulator::SseAccumulator;
pub use switch_mode::{RoundRobinCursor, SwitchMode};
pub use tool_call_parse::parse_message_tool_calls;
