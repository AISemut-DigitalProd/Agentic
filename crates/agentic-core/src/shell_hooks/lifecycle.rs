use std::path::Path;

use serde::Serialize;

use super::consent::ConsentPort;
use super::outcome::HookOutcome;
use super::registry::ShellHooks;
use super::run::{evaluate, spawn};
use super::spec::HookEvent;
use crate::safety::redact_secrets;

#[derive(Debug, Clone, Copy)]
pub struct LifecycleCall<'a> {
    pub event: HookEvent,
    pub task: &'a str,
    pub final_answer: Option<&'a str>,
    pub stop_attempt: u32,
    pub session_id: &'a str,
    pub cwd: &'a Path,
}

#[derive(Serialize)]
struct LifecyclePayload<'a> {
    hook_event_name: &'static str,
    task: String,
    final_answer: Option<String>,
    stop_attempt: u32,
    session_id: &'a str,
    cwd: String,
}

fn lifecycle_payload(call: &LifecycleCall<'_>) -> String {
    let payload = LifecyclePayload {
        hook_event_name: call.event.as_str(),
        task: redact_secrets(call.task),
        final_answer: call.final_answer.map(redact_secrets),
        stop_attempt: call.stop_attempt,
        session_id: call.session_id,
        cwd: call.cwd.display().to_string(),
    };
    serde_json::to_string(&payload).unwrap_or_default()
}

impl ShellHooks {
    pub fn has_lifecycle_hook(&self, event: HookEvent) -> bool {
        self.specs.iter().any(|spec| spec.event == event)
    }

    pub async fn run_lifecycle(
        &self,
        call: LifecycleCall<'_>,
        port: &dyn ConsentPort,
    ) -> HookOutcome {
        let payload = lifecycle_payload(&call);
        let mut context = Vec::new();
        for spec in self.specs.iter().filter(|spec| spec.event == call.event) {
            if !self.is_permitted(spec, port).await {
                continue;
            }
            match evaluate(spec, spawn(spec, &payload, call.cwd).await) {
                HookOutcome::Block(message) => return HookOutcome::Block(message),
                HookOutcome::Context(text) => context.push(text),
                HookOutcome::Proceed | HookOutcome::Modify(_) => {}
            }
        }
        match context.is_empty() {
            true => HookOutcome::Proceed,
            false => HookOutcome::Context(context.join("\n")),
        }
    }
}
