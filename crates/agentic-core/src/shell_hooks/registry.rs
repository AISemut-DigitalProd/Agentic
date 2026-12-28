use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::consent::{ConsentPort, ConsentStore};
use super::outcome::HookOutcome;
use super::run::{evaluate, spawn};
use super::spec::{HookEvent, HookSpec};

#[derive(Debug, Clone, Copy)]
pub struct HookCall<'a> {
    pub event: HookEvent,
    pub tool_name: &'a str,
    pub tool_input: &'a Value,
    pub session_id: &'a str,
    pub cwd: &'a Path,
}

#[derive(Serialize)]
struct Payload<'a> {
    hook_event_name: &'static str,
    tool_name: &'a str,
    tool_input: &'a Value,
    session_id: &'a str,
    cwd: String,
}

pub struct ShellHooks {
    specs: Vec<HookSpec>,
    consent: ConsentStore,
}

fn serialize_payload(call: &HookCall<'_>) -> String {
    let payload = Payload {
        hook_event_name: call.event.as_str(),
        tool_name: call.tool_name,
        tool_input: call.tool_input,
        session_id: call.session_id,
        cwd: call.cwd.display().to_string(),
    };
    serde_json::to_string(&payload).unwrap_or_default()
}

impl ShellHooks {
    pub fn new(specs: Vec<HookSpec>, consent: ConsentStore) -> Self {
        Self { specs, consent }
    }

    pub fn has_hook_for(&self, event: HookEvent, tool_name: &str) -> bool {
        self.specs
            .iter()
            .any(|spec| spec.event == event && spec.matches_tool(tool_name))
    }

    pub fn unapproved_for(&self, tool_name: &str) -> Option<&HookSpec> {
        self.specs.iter().find(|spec| {
            spec.matches_tool(tool_name) && !self.consent.is_approved(spec.event, &spec.command)
        })
    }

    pub fn approve(&self, spec: &HookSpec) -> std::io::Result<()> {
        self.consent.record(spec.event, &spec.command)
    }

    async fn is_permitted(&self, spec: &HookSpec, port: &dyn ConsentPort) -> bool {
        if self.consent.is_approved(spec.event, &spec.command) {
            return true;
        }
        if !port.approve(spec.event, &spec.command).await {
            return false;
        }
        self.consent.record(spec.event, &spec.command).is_ok()
    }

    pub async fn run(&self, call: HookCall<'_>, port: &dyn ConsentPort) -> HookOutcome {
        let payload = serialize_payload(&call);
        let mut context = Vec::new();
        let mut current_input = call.tool_input.clone();
        for spec in &self.specs {
            if spec.event != call.event || !spec.matches_tool(call.tool_name) {
                continue;
            }
            if !self.is_permitted(spec, port).await {
                continue;
            }
            let result = spawn(spec, &payload, call.cwd).await;
            match evaluate(spec, result) {
                HookOutcome::Block(message) => return HookOutcome::Block(message),
                HookOutcome::Modify(args) => current_input = args,
                HookOutcome::Context(text) => context.push(text),
                HookOutcome::Proceed => {}
            }
        }
        if current_input != *call.tool_input {
            return HookOutcome::Modify(current_input);
        }
        match context.is_empty() {
            true => HookOutcome::Proceed,
            false => HookOutcome::Context(context.join("\n")),
        }
    }
}
