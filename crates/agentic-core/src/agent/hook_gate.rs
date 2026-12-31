use std::future::ready;
use std::thread;
use std::time::Instant;

use serde_json::Value;

use super::completion::ActionOutcome;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use super::safeguards::HookSetup;
use crate::approval::{ConsentRequest, Risk};
use crate::safety::redact_secrets;
use crate::shell_hooks::{ConsentFuture, ConsentPort, HookCall, HookEvent, HookOutcome};
use crate::ui_text::{self, HOOK_BLOCKED_LOG, HOOK_CONTEXT_LOG};

pub const HOOK_CONSENT_TOOL: &str = "agent.shell_hook";
const TOOL_ROLE: &str = "tool";
const CONTENT_KEY: &str = "content";
const ROLE_KEY: &str = "role";
const CONTEXT_PREFIX: &str = "\n[hook context] ";

pub(super) struct SkipUnapproved;

impl ConsentPort for SkipUnapproved {
    fn approve(&self, _event: HookEvent, _command: &str) -> ConsentFuture<'_> {
        Box::pin(ready(false))
    }
}

fn blocked_observation(tool: &str, message: &str) -> String {
    format!(
        "Blocked by a shell hook before running {tool}: {message}. Do not retry the same call; choose another approach or ask the user."
    )
}

fn run_hook(
    setup: &HookSetup,
    event: HookEvent,
    tool: &str,
    input: &Value,
    session: &str,
) -> HookOutcome {
    let call = HookCall {
        event,
        tool_name: tool,
        tool_input: input,
        session_id: session,
        cwd: &setup.cwd,
    };
    let hooks = &setup.hooks;
    thread::scope(|scope| {
        scope
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build();
                match runtime {
                    Ok(runtime) => runtime.block_on(hooks.run(call, &SkipUnapproved)),
                    Err(_) => HookOutcome::Proceed,
                }
            })
            .join()
            .unwrap_or(HookOutcome::Proceed)
    })
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn consent_and_hooks_hold(
        &mut self,
        name: &str,
        action: &Value,
        now: Instant,
    ) -> bool {
        self.blocked_by_rule(name, action, now)
            || self.refuses_repeated_denial(name, action, now)
            || self.hook_consent_held(name, action)
            || self.held_for_consent(name, action, now)
            || self.pre_hook_blocks(name, action, now)
    }

    fn hook_consent_held(&mut self, name: &str, action: &Value) -> bool {
        let Some(setup) = self.safeguards.hooks.clone() else {
            return false;
        };
        while let Some(spec) = setup.hooks.unapproved_for(name) {
            let request = ConsentRequest {
                risk: Risk::External,
                tool: HOOK_CONSENT_TOOL.to_string(),
                host: spec.command.clone(),
            };
            if !self.hook_consent_granted(&request) {
                self.hold(action, request, None);
                return true;
            }
            if setup.hooks.approve(spec).is_err() {
                return false;
            }
        }
        false
    }

    fn hook_consent_granted(&mut self, request: &ConsentRequest) -> bool {
        self.state
            .grants
            .allow_once
            .take()
            .is_some_and(|(tool, host)| tool == request.tool && host == request.host)
    }

    fn pre_hook_blocks(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        let Some(observation) = self.pre_hook_refusal(name, action) else {
            return false;
        };
        self.apply_outcome(ActionOutcome::Continue { observation }, now);
        true
    }

    pub(super) fn pre_hook_refusal(&self, name: &str, action: &Value) -> Option<String> {
        let setup = self.safeguards.hooks.clone()?;
        if !setup.hooks.has_hook_for(HookEvent::PreToolCall, name) {
            return None;
        }
        let session = self.session_id();
        let outcome = run_hook(&setup, HookEvent::PreToolCall, name, action, &session);
        let HookOutcome::Block(message) = outcome else {
            return None;
        };
        self.ui.log(&ui_text::render(
            HOOK_BLOCKED_LOG,
            &[("tool", name), ("message", &message)],
        ));
        Some(blocked_observation(name, &message))
    }

    pub(super) fn run_post_hooks(&mut self, name: &str, action: &Value) {
        let Some(setup) = self.safeguards.hooks.clone() else {
            return;
        };
        if !setup.hooks.has_hook_for(HookEvent::PostToolCall, name) {
            return;
        }
        let session = self.session_id();
        let outcome = run_hook(&setup, HookEvent::PostToolCall, name, action, &session);
        if let HookOutcome::Context(text) = outcome {
            self.append_hook_context(name, &text);
        }
    }

    fn append_hook_context(&mut self, name: &str, text: &str) {
        let Some(last) = self.state.messages.last_mut() else {
            return;
        };
        if last[ROLE_KEY] != TOOL_ROLE {
            return;
        }
        let existing = last[CONTENT_KEY].as_str().unwrap_or_default();
        let merged = format!("{existing}{CONTEXT_PREFIX}{}", redact_secrets(text));
        last[CONTENT_KEY] = merged.into();
        self.ui
            .log(&ui_text::render(HOOK_CONTEXT_LOG, &[("tool", name)]));
    }
}
