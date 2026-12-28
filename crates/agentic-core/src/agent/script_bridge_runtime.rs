use serde_json::json;

use super::builtin::builtin_name;
use super::completion::ActionOutcome;
use super::observation_event::Observation;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::script_bridge::{ScriptCall, ScriptReply};
use crate::tools::tool_call_to_action;

const TEXT_KEY: &str = "text";
const NO_RESULT: &str = "tool finished without a result for the script";

fn text_reply(text: String) -> ScriptReply {
    Ok(json!({ TEXT_KEY: text }))
}

fn observation_reply(observation: Observation) -> ScriptReply {
    match observation.failure {
        Some(_) => Err(observation.text),
        None => text_reply(observation.text),
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn accept_script_call(&mut self, call: ScriptCall) {
        let action = tool_call_to_action(&call.tool, &call.args);
        if let Err(message) = self.admit_script_action(builtin_name(&action), &action) {
            let _ = call.reply.send(Err(message));
            return;
        }
        let result = match self.executor.execute(&action) {
            ActionOutcome::Continue { observation } | ActionOutcome::Wait { observation, .. } => {
                text_reply(observation)
            }
            ActionOutcome::Async => {
                self.state.script_reply = Some(call.reply);
                return;
            }
            _ => Err(NO_RESULT.to_string()),
        };
        let _ = call.reply.send(result);
    }

    pub(super) fn deliver_script_reply(&mut self, observation: &Observation) -> bool {
        let Some(reply) = self.state.script_reply.take() else {
            return false;
        };
        let _ = reply.send(observation_reply(observation.clone()));
        true
    }
}
