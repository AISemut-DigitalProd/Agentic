use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use serde_json::json;

use super::approval_pending::PendingApproval;
use super::completion::CompletionEvent;
use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::{AgentRuntime, RUNNING_STATUS};
use super::script_bridge::await_reply;
use super::status::set_status;
use crate::approval::ConsentRequest;
use crate::code::CancelFlag;
use crate::script_rpc::ApprovalPort;
use crate::tools::ACTION_KEY;
use crate::ui_text::{self, CONSENT_WAIT_LOG, DENIED_LOG, WAITING_PERMISSION_STATUS};

pub const SCRIPT_APPROVAL_TIMEOUT: Duration = Duration::from_secs(120);
const SCRIPT_APPROVAL_GRACE: Duration = Duration::from_secs(10);

#[derive(Debug, Clone)]
pub struct ScriptApproval {
    pub(super) request: ConsentRequest,
    pub(super) reply: Sender<bool>,
}

impl PartialEq for ScriptApproval {
    fn eq(&self, other: &Self) -> bool {
        self.request == other.request
    }
}

#[derive(Debug, Clone)]
pub struct ScriptApprovalWait {
    pub(super) reply: Sender<bool>,
    pub(super) deadline: Instant,
}

pub(super) struct BridgeApprover {
    completions: Sender<CompletionEvent>,
    cancel: CancelFlag,
}

impl BridgeApprover {
    pub(super) fn new(completions: Sender<CompletionEvent>, cancel: CancelFlag) -> Self {
        Self {
            completions,
            cancel,
        }
    }
}

impl ApprovalPort for BridgeApprover {
    fn confirm(&mut self, request: &ConsentRequest) -> bool {
        let (reply, answer) = channel();
        let ask = ScriptApproval {
            request: request.clone(),
            reply,
        };
        if self
            .completions
            .send(CompletionEvent::ScriptApproval(ask))
            .is_err()
        {
            return false;
        }
        let timeout = SCRIPT_APPROVAL_TIMEOUT + SCRIPT_APPROVAL_GRACE;
        await_reply(&answer, &self.cancel, timeout).unwrap_or(false)
    }
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn accept_script_approval(&mut self, ask: ScriptApproval, now: Instant) {
        if self.state.pending_approval.is_some() {
            let _ = ask.reply.send(false);
            return;
        }
        let pending = PendingApproval {
            action: json!({ ACTION_KEY: ask.request.tool }),
            request: ask.request,
            view: None,
        };
        let detail = pending.detail();
        self.ui
            .log(&ui_text::render(CONSENT_WAIT_LOG, &[("detail", &detail)]));
        self.state.pending_approval = Some(pending);
        self.state.script_approval = Some(ScriptApprovalWait {
            reply: ask.reply,
            deadline: now + SCRIPT_APPROVAL_TIMEOUT,
        });
        set_status(&mut self.state, &self.ui, WAITING_PERMISSION_STATUS);
    }

    pub(super) fn expire_script_approval(&mut self, now: Instant) {
        let expired = self
            .state
            .script_approval
            .as_ref()
            .is_some_and(|wait| now >= wait.deadline);
        if expired {
            self.deny_script_approval();
        }
    }

    pub(super) fn answer_script_approval(&mut self, allowed: bool) -> bool {
        let Some(wait) = self.state.script_approval.take() else {
            return false;
        };
        self.state.pending_approval = None;
        let _ = wait.reply.send(allowed);
        set_status(&mut self.state, &self.ui, RUNNING_STATUS);
        true
    }

    pub(super) fn deny_script_approval(&mut self) -> bool {
        if self.state.script_approval.is_none() {
            return false;
        }
        self.ui.log(DENIED_LOG);
        self.answer_script_approval(false)
    }
}
