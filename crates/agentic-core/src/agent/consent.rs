use std::time::Instant;

use serde_json::Value;

use super::approval_pending::{PendingApproval, is_view_bound};
use super::image_consent::image_consent_spec;
use super::ports::{ActionExecutor, AgentUi, LlmPort, PageView};
use super::runtime::AgentRuntime;
use super::status::set_status;
use crate::approval::{
    ConsentRequest, ConsentSpec, GateDecision, HostSource, RuleEffect, consent_spec, host_of_url,
    is_web_url,
};
use crate::tools::is_browser_host_tool;
use crate::ui_text::{self, CONSENT_WAIT_LOG, WAITING_PERMISSION_STATUS};

const WAITING_STATUS: &str = WAITING_PERMISSION_STATUS;
const NAVIGATE: &str = "navigate";
const URL_KEY: &str = "url";
const INDEX_KEY: &str = "index";

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub(super) fn consent_request(
        &self,
        name: &str,
        action: &Value,
    ) -> Option<(ConsentRequest, Option<PageView>)> {
        let image_spec = || image_consent_spec(self.files.as_ref(), name, action);
        let spec = consent_spec(name, action).or_else(image_spec)?;
        let view = self.executor.page_view();
        let page_host = view.as_ref().map(|v| v.host.clone()).unwrap_or_default();
        let host = self.resolve_host(&spec, action, &page_host)?;
        if name == NAVIGATE && host == page_host {
            return None;
        }
        let risk = self.approvals.accounts.escalate(spec.risk, &host, action);
        let request = ConsentRequest {
            risk,
            tool: spec.tool,
            host,
        };
        Some((request, view))
    }

    pub(super) fn held_for_consent(&mut self, name: &str, action: &Value, now: Instant) -> bool {
        if self.approvals.headless && is_browser_host_tool(name) {
            return false;
        }
        let Some((request, view)) = self.consent_request(name, action) else {
            return false;
        };
        if self.refuses_denial_workaround(name, &request, now) {
            return true;
        }
        let effect = self.rule_effect(name, action);
        if self
            .approvals
            .decide(&mut self.state.grants, &request, effect)
            == GateDecision::Allow
        {
            return false;
        }
        if effect != Some(RuleEffect::Ask) && self.smart_allows(name, action, &request) {
            return false;
        }
        if self.refuses_after_denials(name, now) {
            return true;
        }
        self.hold(action, request, view);
        true
    }

    pub(super) fn hold(&mut self, action: &Value, request: ConsentRequest, view: Option<PageView>) {
        let view = view.filter(|_| is_view_bound(&request.tool));
        let pending = PendingApproval {
            action: action.clone(),
            request,
            view,
        };
        let detail = pending.detail();
        self.ui
            .log(&ui_text::render(CONSENT_WAIT_LOG, &[("detail", &detail)]));
        self.state.pending_approval = Some(pending);
        self.state.running = false;
        self.state.pending_at = None;
        set_status(&mut self.state, &self.ui, WAITING_STATUS);
        self.save_run(false);
    }

    fn resolve_host(&self, spec: &ConsentSpec, action: &Value, page_host: &str) -> Option<String> {
        match spec.host {
            HostSource::Page => Some(page_host.to_string()),
            HostSource::Fixed(host) => Some(host.to_string()),
            HostSource::TabIndex => {
                let index = action[INDEX_KEY].as_u64().unwrap_or_default() as usize;
                self.executor.tab_host(index)
            }
            HostSource::ActionUrl => {
                let url = action[URL_KEY].as_str().unwrap_or_default();
                is_web_url(url).then(|| host_of_url(url))
            }
        }
    }
}
