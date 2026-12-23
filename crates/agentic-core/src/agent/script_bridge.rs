use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use serde_json::Value;

use super::completion::CompletionEvent;
use super::script_host::{FILE_TOOLS, FileToolHost};
use crate::code::CancelFlag;
use crate::files::FileTools;
use crate::script_rpc::ToolHost;

pub(super) type ScriptReply = Result<Value, String>;

const BRIDGE_POLL: Duration = Duration::from_millis(20);
const BRIDGE_TIMEOUT: Duration = Duration::from_secs(120);
const RUNTIME_GONE: &str = "agent runtime is not available";
const CALL_CANCELLED: &str = "script was cancelled";
const CALL_TIMED_OUT: &str = "tool call timed out";

#[derive(Debug, Clone)]
pub struct ScriptCall {
    pub(super) tool: String,
    pub(super) args: Value,
    pub(super) reply: Sender<ScriptReply>,
}

impl PartialEq for ScriptCall {
    fn eq(&self, other: &Self) -> bool {
        self.tool == other.tool && self.args == other.args
    }
}

pub(super) struct BridgeToolHost {
    files: FileToolHost,
    completions: Sender<CompletionEvent>,
    cancel: CancelFlag,
}

impl BridgeToolHost {
    pub(super) fn new(
        files: FileTools,
        completions: Sender<CompletionEvent>,
        cancel: CancelFlag,
    ) -> Self {
        Self {
            files: FileToolHost::new(files),
            completions,
            cancel,
        }
    }

    fn call_runtime(&self, tool: &str, args: &Value) -> ScriptReply {
        let (reply, answer) = channel();
        let call = ScriptCall {
            tool: tool.to_string(),
            args: args.clone(),
            reply,
        };
        self.completions
            .send(CompletionEvent::ScriptCall(call))
            .map_err(|_| RUNTIME_GONE.to_string())?;
        await_reply(&answer, &self.cancel, BRIDGE_TIMEOUT)?
    }
}

pub(super) fn await_reply<T>(
    answer: &Receiver<T>,
    cancel: &CancelFlag,
    timeout: Duration,
) -> Result<T, String> {
    let deadline = Instant::now() + timeout;
    loop {
        if cancel.is_cancelled() {
            return Err(CALL_CANCELLED.to_string());
        }
        if Instant::now() >= deadline {
            return Err(CALL_TIMED_OUT.to_string());
        }
        match answer.recv_timeout(BRIDGE_POLL) {
            Ok(result) => return Ok(result),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Err(RUNTIME_GONE.to_string()),
        }
    }
}

impl ToolHost for BridgeToolHost {
    fn call(&mut self, tool: &str, args: &Value) -> ScriptReply {
        if FILE_TOOLS.contains(&tool) {
            return self.files.call(tool, args);
        }
        self.call_runtime(tool, args)
    }
}
