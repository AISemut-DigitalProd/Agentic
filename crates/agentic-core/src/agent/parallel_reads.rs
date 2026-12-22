use std::thread;
use std::time::Instant;

use serde_json::Value;

use super::builtin::builtin_name;
use super::builtin_files::ERROR_PREFIX;
use super::file_readers::reader_output;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::files::FileTools;
use crate::tools::{BatchSegment, plan_batch, tool_call_to_action};

pub const MAX_PARALLEL_READS: usize = 8;
const READER_PANICKED: &str = "file reader thread panicked";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn dispatch_parallel_reads(&mut self, now: Instant) -> bool {
        let Some(actions) = self.parallel_head() else {
            return false;
        };
        let Some(files) = self.files.as_ref() else {
            return false;
        };
        let agent = self.session_id();
        let outputs = read_concurrently(files, &agent, &actions);
        for output in outputs {
            if !self.ready_for_next_read() {
                break;
            }
            let Some(action) = self.take_next_call() else {
                break;
            };
            self.settle_parallel_read(&action, output, now);
        }
        true
    }

    fn parallel_head(&mut self) -> Option<Vec<Value>> {
        let calls = self.state.tool_queue.make_contiguous();
        let Some(&BatchSegment::Parallel(count)) = plan_batch(calls).first() else {
            return None;
        };
        let head = &calls[..count];
        let actions: Vec<Value> = head
            .iter()
            .map(|call| tool_call_to_action(&call.name, &call.arguments))
            .collect();
        let routed_as_called = head
            .iter()
            .zip(&actions)
            .all(|(call, action)| builtin_name(action) == call.name);
        routed_as_called.then_some(actions)
    }

    fn ready_for_next_read(&self) -> bool {
        self.state.running && !self.state.tool_loop.halt_pending()
    }

    fn settle_parallel_read(&mut self, action: &Value, output: String, now: Instant) {
        let name = builtin_name(action).to_string();
        if !self.admit_action(&name, action, now) {
            return;
        }
        let outcome = self.settle_reader(&name, action, output);
        self.apply_outcome(outcome, now);
    }
}

fn read_concurrently(files: &FileTools, agent: &str, actions: &[Value]) -> Vec<String> {
    actions
        .chunks(MAX_PARALLEL_READS)
        .flat_map(|chunk| read_chunk(files, agent, chunk))
        .collect()
}

fn read_chunk(files: &FileTools, agent: &str, chunk: &[Value]) -> Vec<String> {
    thread::scope(|scope| {
        let handles: Vec<_> = chunk
            .iter()
            .map(|action| {
                scope.spawn(move || reader_output(files, agent, builtin_name(action), action))
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| format!("{ERROR_PREFIX} {READER_PANICKED}"))
            })
            .collect()
    })
}
