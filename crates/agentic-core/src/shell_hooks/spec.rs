use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::sandbox::{Origin, SandboxConfig};

pub const DEFAULT_TIMEOUT_SECONDS: u64 = 60;
pub const MAX_TIMEOUT_SECONDS: u64 = 300;
const PRE_TOOL_KEY: &str = "pre_tool_call";
const POST_TOOL_KEY: &str = "post_tool_call";
const RUN_END_KEY: &str = "run_end";
const SESSION_START_KEY: &str = "session_start";
const STOP_KEY: &str = "stop";
const EVENTS: [HookEvent; 5] = [
    HookEvent::PreToolCall,
    HookEvent::PostToolCall,
    HookEvent::RunEnd,
    HookEvent::SessionStart,
    HookEvent::Stop,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HookEvent {
    PreToolCall,
    PostToolCall,
    RunEnd,
    SessionStart,
    Stop,
}

impl HookEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            HookEvent::PreToolCall => PRE_TOOL_KEY,
            HookEvent::PostToolCall => POST_TOOL_KEY,
            HookEvent::RunEnd => RUN_END_KEY,
            HookEvent::SessionStart => SESSION_START_KEY,
            HookEvent::Stop => STOP_KEY,
        }
    }

    pub fn is_blocking(self) -> bool {
        matches!(self, HookEvent::PreToolCall | HookEvent::Stop)
    }
}

#[derive(Debug, Clone)]
pub struct HookSpec {
    pub event: HookEvent,
    pub command: String,
    pub matcher: Option<Regex>,
    pub timeout_seconds: u64,
    pub fail_closed: bool,
    pub origin: Origin,
    pub sandbox: SandboxConfig,
}

impl HookSpec {
    pub fn matches_tool(&self, tool_name: &str) -> bool {
        self.matcher
            .as_ref()
            .is_none_or(|pattern| pattern.is_match(tool_name))
    }
}

fn anchored(source: &str) -> Option<Regex> {
    Regex::new(&format!("^(?:{})$", source.trim())).ok()
}

fn parse_timeout(raw: &Value) -> u64 {
    match raw.get("timeout").and_then(Value::as_u64) {
        Some(seconds) if seconds >= 1 => seconds.min(MAX_TIMEOUT_SECONDS),
        _ => DEFAULT_TIMEOUT_SECONDS,
    }
}

fn parse_entry(event: HookEvent, raw: &Value, origin: Origin) -> Option<HookSpec> {
    let command = raw.get("command")?.as_str()?.trim();
    if command.is_empty() {
        return None;
    }
    let matcher = raw
        .get("matcher")
        .and_then(Value::as_str)
        .filter(|source| !source.trim().is_empty());
    let matcher = match matcher {
        Some(source) => Some(anchored(source)?),
        None => None,
    };
    let fail_closed = raw
        .get("fail_closed")
        .or_else(|| raw.get("failClosed"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Some(HookSpec {
        event,
        command: command.to_string(),
        matcher,
        timeout_seconds: parse_timeout(raw),
        fail_closed: fail_closed && event.is_blocking(),
        origin,
        sandbox: SandboxConfig::parse(raw),
    })
}

pub fn parse_hooks(config: &Value) -> Vec<HookSpec> {
    parse_hooks_from(config, Origin::Global)
}

pub fn parse_hooks_from(config: &Value, origin: Origin) -> Vec<HookSpec> {
    EVENTS
        .into_iter()
        .flat_map(|event| {
            config
                .get(event.as_str())
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(move |raw| parse_entry(event, raw, origin))
        })
        .collect()
}
