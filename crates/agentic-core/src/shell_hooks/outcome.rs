use serde_json::Value;

pub const BLOCK_EXIT_CODE: i32 = 2;
pub const DEFAULT_BLOCK_MESSAGE: &str = "Blocked by shell hook.";

#[derive(Debug, Clone, PartialEq)]
pub enum HookOutcome {
    Proceed,
    Block(String),
    Modify(Value),
    Context(String),
}
