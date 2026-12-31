#[path = "support/null_ui.rs"]
mod null_ui;

use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, LlmPort, ReplySlot, fill_slot,
};
use agentic_core::approval::{Approvals, PatternRule, PermissionRules};
use agentic_core::llm::{ChatReply, ToolCall};
use null_ui::NullUi;
use serde_json::{Value, json};

const TICK: Duration = Duration::from_secs(4);
const TICKS: u32 = 3;
const CLICK: &str = "click";
const MATCH_REF: &str = "*e5*";

#[derive(Default)]
struct Executed(Mutex<Vec<String>>);

struct RecordingExecutor(Arc<Executed>);

impl ActionExecutor for RecordingExecutor {
    fn execute(&mut self, action: &Value) -> ActionOutcome {
        let name = action["action"].as_str().unwrap_or_default().to_string();
        self.0.0.lock().unwrap().push(name);
        ActionOutcome::Continue {
            observation: "ok".into(),
        }
    }
}

struct ClickOnce;

impl LlmPort for ClickOnce {
    fn start(&self, _messages: Vec<Value>, sink: ReplySlot) {
        let call = ToolCall {
            id: "call_0".into(),
            name: CLICK.into(),
            arguments: json!({"ref": "e5"}),
        };
        let reply = ChatReply {
            tool_calls: vec![call],
            used_native_tools: true,
            ..Default::default()
        };
        fill_slot(&sink, Ok(reply));
    }
}

fn rule(pattern: &str) -> Vec<PatternRule> {
    vec![PatternRule {
        tool: CLICK.into(),
        pattern: pattern.into(),
    }]
}

fn run(auto_allow: bool, rules: PermissionRules) -> (Vec<String>, bool, Vec<String>) {
    let executed = Arc::new(Executed::default());
    let approvals = Approvals {
        auto_allow,
        rules,
        ..Approvals::default()
    };
    let (_sender, receiver) = channel();
    let mut runtime = AgentRuntime::new(
        RecordingExecutor(Arc::clone(&executed)),
        ClickOnce,
        NullUi,
        receiver,
    )
    .with_approvals(approvals);
    let mut now = Instant::now();
    runtime.start("SYS", "task", now);
    for _ in 0..TICKS {
        now += TICK;
        runtime.tick(now);
    }
    let messages = runtime
        .state
        .messages
        .iter()
        .filter_map(|m| m["content"].as_str().map(str::to_string))
        .collect();
    let ran = executed.0.lock().unwrap().clone();
    (ran, runtime.state.pending_approval.is_some(), messages)
}

#[test]
fn deny_rule_blocks_the_tool_even_with_yes() {
    let rules = PermissionRules {
        deny: rule(MATCH_REF),
        ..PermissionRules::default()
    };
    let (ran, pending, messages) = run(true, rules);
    assert!(ran.is_empty());
    assert!(!pending);
    assert!(messages.iter().any(|m| m.contains("permission rule")));
}

#[test]
fn ask_rule_forces_a_prompt_even_with_yes() {
    let rules = PermissionRules {
        ask: rule(MATCH_REF),
        ..PermissionRules::default()
    };
    let (ran, pending, _) = run(true, rules);
    assert!(ran.is_empty());
    assert!(pending);
}

#[test]
fn allow_rule_skips_the_prompt() {
    let rules = PermissionRules {
        allow: rule(MATCH_REF),
        ..PermissionRules::default()
    };
    let (ran, pending, _) = run(false, rules);
    assert!(!ran.is_empty());
    assert!(!pending);
}

#[test]
fn unmatched_rule_changes_nothing() {
    let rules = PermissionRules {
        deny: rule("*zzz*"),
        ..PermissionRules::default()
    };
    let (ran, _, _) = run(true, rules);
    assert!(!ran.is_empty());
}
