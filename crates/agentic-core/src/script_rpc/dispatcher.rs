use serde_json::Value;

use super::allowlist::{ToolPolicy, tool_policy};
use super::limits::{MAX_CALLS_PER_SCRIPT, MAX_OUTPUT_BYTES};
use super::port::{ApprovalPort, ToolHost};
use super::protocol::RpcRequest;
use crate::approval::{
    Approvals, ConsentRequest, GateDecision, Grants, Risk, RuleEffect, carries_bulk_data,
    host_of_url,
};

const URL_ARG: &str = "url";
const LOCAL_HOST: &str = "local";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptError {
    UnknownTool,
    CallLimit,
    OutputLimit,
    NotApproved,
    ToolFailed(String),
}

impl ScriptError {
    pub fn message(&self) -> String {
        match self {
            Self::UnknownTool => "tool is not allowed in scripts".to_string(),
            Self::CallLimit => "call limit reached".to_string(),
            Self::OutputLimit => "output limit reached".to_string(),
            Self::NotApproved => "action was not approved".to_string(),
            Self::ToolFailed(reason) => reason.clone(),
        }
    }
}

pub struct Dispatcher<'a, H: ToolHost, A: ApprovalPort> {
    host: H,
    approver: A,
    approvals: &'a Approvals,
    grants: Grants,
    calls: usize,
    output_bytes: usize,
}

impl<'a, H: ToolHost, A: ApprovalPort> Dispatcher<'a, H, A> {
    pub fn new(host: H, approver: A, approvals: &'a Approvals, grants: Grants) -> Self {
        Self {
            host,
            approver,
            approvals,
            grants,
            calls: 0,
            output_bytes: 0,
        }
    }

    pub fn calls(&self) -> usize {
        self.calls
    }

    pub fn dispatch(&mut self, request: &RpcRequest) -> Result<Value, ScriptError> {
        let policy = tool_policy(&request.tool).ok_or(ScriptError::UnknownTool)?;
        if self.calls >= MAX_CALLS_PER_SCRIPT {
            return Err(ScriptError::CallLimit);
        }
        if self.output_bytes >= MAX_OUTPUT_BYTES {
            return Err(ScriptError::OutputLimit);
        }
        self.require_approval(request, policy)?;
        self.calls += 1;
        let value = self
            .host
            .call(&request.tool, &request.args)
            .map_err(ScriptError::ToolFailed)?;
        self.output_bytes += value.to_string().len();
        Ok(value)
    }

    fn require_approval(
        &mut self,
        request: &RpcRequest,
        policy: ToolPolicy,
    ) -> Result<(), ScriptError> {
        let consent = ConsentRequest {
            risk: script_risk(request, policy),
            tool: request.tool.clone(),
            host: consent_host(request, policy),
        };
        let subject = request.args.to_string();
        let effect = self.approvals.rules.effect(&request.tool, &subject);
        if effect == Some(RuleEffect::Deny) {
            return Err(ScriptError::NotApproved);
        }
        let decision = self.approvals.decide(&mut self.grants, &consent, effect);
        if decision == GateDecision::Allow || self.approver.confirm(&consent) {
            return Ok(());
        }
        Err(ScriptError::NotApproved)
    }
}

fn consent_host(request: &RpcRequest, policy: ToolPolicy) -> String {
    if !policy.takes_url {
        return LOCAL_HOST.to_string();
    }
    request.args[URL_ARG]
        .as_str()
        .map(host_of_url)
        .unwrap_or_default()
}

fn script_risk(request: &RpcRequest, policy: ToolPolicy) -> Risk {
    let url = request.args[URL_ARG].as_str().unwrap_or_default();
    if policy.takes_url && carries_bulk_data(url) {
        return Risk::External;
    }
    policy.risk
}
