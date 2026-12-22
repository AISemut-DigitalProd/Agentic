use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};

use agentic_core::agent::{
    ActionExecutor, ActionOutcome, AgentRuntime, AgentUi, LlmPort, ReplySlot, SIDE_QUESTION_PROMPT,
    fill_slot, fork_messages, trim_snapshot_for_fork,
};
use agentic_core::llm::ChatReply;
use serde_json::{Value, json};

struct IdleExecutor;

impl ActionExecutor for IdleExecutor {
    fn execute(&mut self, _action: &Value) -> ActionOutcome {
        ActionOutcome::Continue {
            observation: String::new(),
        }
    }
}

struct SilentUi;

impl AgentUi for SilentUi {
    fn log(&self, _line: &str) {}
    fn status(&self, _text: &str) {}
}

fn text_reply(content: &str) -> ChatReply {
    ChatReply {
        content: content.to_string(),
        ..Default::default()
    }
}

const QUESTION: &str = "what is the capital of France?";
const ANSWER: &str = "  Paris.  ";

#[derive(Clone, Default)]
struct SideLlm {
    forks: Arc<Mutex<Vec<Vec<Value>>>>,
    reply: Arc<Mutex<Option<ChatReply>>>,
    supported: bool,
}

impl SideLlm {
    fn answering(reply: ChatReply) -> Self {
        Self {
            reply: Arc::new(Mutex::new(Some(reply))),
            supported: true,
            ..Self::default()
        }
    }
}

impl LlmPort for SideLlm {
    fn start(&self, _messages: Vec<Value>, _sink: ReplySlot) {
        panic!("the main loop must not be driven by a side question");
    }

    fn ask_side(&self, messages: Vec<Value>, sink: ReplySlot) -> bool {
        if !self.supported {
            return false;
        }
        self.forks.lock().unwrap().push(messages);
        if let Some(reply) = self.reply.lock().unwrap().take() {
            fill_slot(&sink, Ok(reply));
        }
        true
    }
}

fn history() -> Vec<Value> {
    vec![
        json!({"role": "system", "content": "be helpful"}),
        json!({"role": "user", "content": "plan a trip"}),
        json!({"role": "assistant", "content": "where to?"}),
        json!({"role": "user", "content": "somewhere in Europe"}),
        json!({"role": "assistant", "content": null, "tool_calls": [{"id": "c1"}]}),
        json!({"role": "tool", "tool_call_id": "c1", "content": "result"}),
    ]
}

fn runtime(llm: SideLlm) -> AgentRuntime<IdleExecutor, SideLlm, SilentUi> {
    let (_sender, receiver) = channel();
    let mut runtime = AgentRuntime::new(IdleExecutor, llm, SilentUi, receiver);
    runtime.state.messages = history();
    runtime
}

#[test]
fn history_is_byte_identical_after_a_side_question() {
    let llm = SideLlm::answering(text_reply(ANSWER));
    let rt = runtime(llm);
    let before = serde_json::to_string(&rt.state.messages).unwrap();
    let answer = rt.ask_side_question(QUESTION).unwrap();
    assert_eq!(answer.poll(), Some(Ok("Paris.".to_string())));
    let after = serde_json::to_string(&rt.state.messages).unwrap();
    assert_eq!(before, after);
}

#[test]
fn fork_keeps_the_history_prefix_and_appends_the_question() {
    let llm = SideLlm::answering(text_reply(ANSWER));
    let rt = runtime(llm.clone());
    rt.ask_side_question(QUESTION).unwrap();
    let forks = llm.forks.lock().unwrap();
    let fork = &forks[0];
    let kept = &history()[..3];
    assert_eq!(&fork[..3], kept);
    assert_eq!(fork.len(), 4);
    let last = &fork[3];
    assert_eq!(last["role"], "user");
    let content = last["content"].as_str().unwrap();
    assert!(content.starts_with(SIDE_QUESTION_PROMPT));
    assert!(content.ends_with(QUESTION));
}

#[test]
fn unresolved_tool_tail_is_trimmed_only_from_the_end() {
    let trimmed = trim_snapshot_for_fork(&history());
    assert_eq!(trimmed, history()[..3].to_vec());
    let complete = history()[..3].to_vec();
    assert_eq!(trim_snapshot_for_fork(&complete), complete);
    assert!(trim_snapshot_for_fork(&[json!({"role": "user", "content": "hi"})]).is_empty());
}

#[test]
fn fork_messages_leaves_the_source_untouched() {
    let source = history();
    let snapshot = source.clone();
    let fork = fork_messages(&source, QUESTION);
    assert_eq!(source, snapshot);
    assert_eq!(fork.last().unwrap()["role"], "user");
}

#[test]
fn empty_question_is_rejected_without_calling_the_model() {
    let llm = SideLlm::answering(text_reply(ANSWER));
    let rt = runtime(llm.clone());
    assert!(rt.ask_side_question("   ").is_err());
    assert!(llm.forks.lock().unwrap().is_empty());
}

#[test]
fn unsupported_port_reports_unavailable_and_keeps_history() {
    let rt = runtime(SideLlm::default());
    let before = serde_json::to_string(&rt.state.messages).unwrap();
    assert!(rt.ask_side_question(QUESTION).is_err());
    assert_eq!(before, serde_json::to_string(&rt.state.messages).unwrap());
}

#[test]
fn blank_answer_is_an_error_and_pending_answer_is_none() {
    let rt = runtime(SideLlm::answering(text_reply("   ")));
    let answer = rt.ask_side_question(QUESTION).unwrap();
    assert!(answer.poll().is_some_and(|result| result.is_err()));
    assert_eq!(answer.poll(), None);
}
