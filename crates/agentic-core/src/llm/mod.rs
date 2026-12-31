mod attempt_order;
mod breaker;
mod cache_marks;
mod capabilities;
mod chat_reply;
mod chunk;
mod client;
mod completion_parse;
mod connection_test;
mod effort_ladder;
mod effort_stream;
mod endpoint_slots;
mod entitlement;
mod error_kind;
mod error_markers;
mod failover;
mod failure_log;
mod header_duration;
mod json_repair;
mod key_entry;
mod key_pool;
mod key_pool_set;
mod key_rotation;
mod key_status;
mod key_view;
mod marker_match;
mod mixture;
mod model_hints;
mod model_list;
mod model_spec;
mod payload;
mod providers;
mod rate_limit;
mod reasoning;
mod reply_scrub;
mod resolve;
mod route;
mod saving;
mod sse_accumulator;
mod stream_diagnostics;
mod stream_reader;
mod switch_mode;
mod text_mode;
mod think_scrubber;
mod tool_call_parse;
mod tool_probe;
mod transport;
mod usage_counts;

pub use crate::ui_text::{CONNECTION_TIMEOUT_ERROR, MODEL_NOT_CONFIGURED_ERROR, NO_MODELS_ERROR};
pub use attempt_order::build_attempt_order;
pub use breaker::{
    BILLING_COOLDOWN, CircuitBreaker, MAX_DAILY_COOLDOWN, MAX_RESET_COOLDOWN, PERMANENT_COOLDOWN,
    TRANSIENT_COOLDOWN, TRANSIENT_FAILURE_THRESHOLD, seconds_until_utc_midnight,
};
pub use cache_marks::{wants_cache_marks, with_cache_marks};
pub use capabilities::{
    EndpointCapabilities, apply_capabilities, fetch_model_ids, probe_capabilities,
};
pub use chat_reply::{ChatReply, ToolCall};
pub use chunk::Chunk;
pub use client::{ChatRequest, LlmClient};
pub use connection_test::{CONNECTION_TEST_TIMEOUT, connection_failure_hint, test_connection};
pub use effort_ladder::{effort_ladder, reasoning_char_limit};
pub use endpoint_slots::{DEFAULT_ENDPOINT_SLOTS, EndpointSlots};
pub use entitlement::is_entitlement_rejection;
pub use error_kind::{
    ErrorKind, LlmError, classify_error, is_context_or_limit_error, is_quota_exhausted,
    is_rate_limit_error,
};
pub use error_markers::{is_billing_exhausted, is_daily_quota, specific_error_kind};
pub use header_duration::{parse_header_duration, parse_header_seconds};
pub use json_repair::repair_json;
pub use key_pool::{KeyLease, KeyPool, KeyPoolError, QUOTA_COOLDOWN, RATE_LIMIT_COOLDOWN};
pub use key_pool_set::{KeyPoolConfig, KeyPoolSet, PRIMARY_KEY_REFERENCE};
pub use key_rotation::{KeyFailure, SharedKeyPool, classify_key_failure, lock_pool};
pub use key_status::{KeyState, KeyStatus, mask_key};
pub use key_view::KeyView;
pub use mixture::{
    INACTIVE_ERROR, MAX_PROPOSERS, MIN_PROPOSERS, MixtureCaller, MixtureConfig, MixtureStage,
    NO_DRAFTS_ERROR, run_mixture,
};
pub use model_hints::{ModelHints, apply_model_hints};
pub use model_list::{MODEL_LIST_TIMEOUT, list_models};
pub use model_spec::ModelSpec;
pub use payload::{TEMPERATURE, TOOL_CHOICE_AUTO, build_payload, build_payload_with_effort};
pub use providers::{PROVIDERS, Provider};
pub use rate_limit::{
    HeaderPairs, RateLimitBucket, RateLimitState, parse_rate_limit_state, reset_after_from_headers,
};
pub use reasoning::{normalize_effort, normalize_global_effort, reasoning_effort};
pub use reply_scrub::scrub_reply;
pub use resolve::{configured_models, resolve_models};
pub use route::{CHARS_PER_TOKEN, MIN_CONTEXT_TOKENS, messages_need_vision, route_models};
pub use saving::{
    DEFAULT_MAX_LIGHT_CHARS, DEFAULT_MIN_FREE_RAM_MB, Decision, FixedRam, MeminfoRam, Price,
    RamMonitor, Reason, SavingPolicy, SavingsReport, SavingsTracker, Target, TaskKind,
    classify_task, order_models_for, parse_meminfo_available_mb, route_task, target_label,
};
pub use sse_accumulator::SseAccumulator;
pub use stream_diagnostics::{StreamDiagnostics, short_text};
pub use stream_reader::STREAM_IDLE_TIMEOUT;
pub use switch_mode::{RoundRobinCursor, SwitchMode};
pub use text_mode::{ACTION_CATALOG_PROMPT, text_mode_request};
pub use think_scrubber::ThinkScrubber;
pub use tool_call_parse::{INVALID_ARGUMENTS_KEY, parse_message_tool_calls};
pub use tool_probe::{PROBE_TOOL_NAME, probe_tool, test_tool_calling};
pub use transport::{CONNECT_TIMEOUT, REQUEST_TIMEOUT};
