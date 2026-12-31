use std::path::Path;

use serde::Serialize;

use super::consent::ConsentPort;
use super::payload::redact_value;
use super::registry::ShellHooks;
use super::run::spawn;
use super::spec::HookEvent;
use crate::safety::redact_secrets;

#[derive(Debug, Clone)]
pub struct RunStepSummary {
    pub tool: String,
    pub line: String,
}

#[derive(Debug, Clone, Copy)]
pub struct RunEndCall<'a> {
    pub status: &'a str,
    pub final_answer: Option<&'a str>,
    pub steps: &'a [RunStepSummary],
    pub session_id: &'a str,
    pub cwd: &'a Path,
}

#[derive(Serialize)]
struct StepPayload {
    tool: String,
    line: String,
}

#[derive(Serialize)]
struct RunEndPayload<'a> {
    hook_event_name: &'static str,
    status: &'a str,
    final_answer: Option<String>,
    steps: Vec<StepPayload>,
    session_id: &'a str,
    cwd: String,
}

fn run_end_payload(call: &RunEndCall<'_>) -> String {
    let steps = call
        .steps
        .iter()
        .map(|step| StepPayload {
            tool: step.tool.clone(),
            line: redact_secrets(&step.line),
        })
        .collect();
    let payload = RunEndPayload {
        hook_event_name: HookEvent::RunEnd.as_str(),
        status: call.status,
        final_answer: call.final_answer.map(redact_secrets),
        steps,
        session_id: call.session_id,
        cwd: call.cwd.display().to_string(),
    };
    let value = serde_json::to_value(&payload).unwrap_or_default();
    serde_json::to_string(&redact_value(&value)).unwrap_or_default()
}

impl ShellHooks {
    pub fn has_run_end_hook(&self) -> bool {
        self.specs
            .iter()
            .any(|spec| spec.event == HookEvent::RunEnd)
    }

    pub async fn run_end(&self, call: RunEndCall<'_>, port: &dyn ConsentPort) {
        let payload = run_end_payload(&call);
        for spec in self.specs.iter().filter(|s| s.event == HookEvent::RunEnd) {
            if self.is_permitted(spec, port).await {
                spawn(spec, &payload, call.cwd).await;
            }
        }
    }
}
