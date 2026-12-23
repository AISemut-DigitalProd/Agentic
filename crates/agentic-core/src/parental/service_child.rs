use serde_json::Value;

use super::activity::ActivityKind;
use super::approval_queue::ApprovalKind;
use super::filter::FilterDecision;
use super::gate_bridge::{ChildGate, classify_tool, gate_child_action, request_outside_allow_list};
use super::guard::{check_chat, check_tool_call, scan_page};
use super::messages::{
    ACTION_PENDING, BLOCKED_ACTIVITY, NAVIGATION_BLOCKED, NAVIGATION_PENDING, PAGE_BLOCKED,
};
use super::quota::Access;
use super::safe_search::force_safe_search;
use super::service::ParentalService;
use super::study::child_prompt;
use crate::approval::{ConsentRequest, Risk};
use crate::ui_text::render;

const NAVIGATION_TOOLS: [&str; 2] = ["navigate", "open_tab"];
const URL_KEY: &str = "url";
const AREA_CHAT: &str = "chat";
const AREA_TOOL: &str = "tool";
const AREA_NAVIGATION: &str = "navigation";
const AREA_PAGE: &str = "page";
const AREA_QUOTA: &str = "quota";
const AREA_GATE: &str = "gate";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NavigationVerdict {
    Allow,
    Redirect(String),
    Deny {
        message: String,
        request_id: Option<u64>,
    },
}

fn needs_parent(request: &ConsentRequest) -> bool {
    let kind = classify_tool(&request.tool);
    let sensitive = matches!(
        kind,
        ApprovalKind::Purchase | ApprovalKind::Download | ApprovalKind::SendMessage
    );
    sensitive || request.risk == Risk::External
}

impl ParentalService {
    pub fn check_prompt(&self, text: &str) -> Result<(), String> {
        if !self.child_active() {
            return Ok(());
        }
        if let Access::Locked { message } = self.access() {
            return Err(self.refuse(AREA_QUOTA, text, message));
        }
        if let Err(refusal) = check_chat(text) {
            return Err(self.refuse(AREA_CHAT, text, refusal.to_string()));
        }
        self.record_activity(ActivityKind::Question, text);
        Ok(())
    }

    pub fn child_system_prompt(&self) -> Option<String> {
        if !self.child_active() {
            return None;
        }
        let policy = self.policy();
        let study = policy.study_mode || self.access() == Access::StudyOnly;
        Some(child_prompt(policy.child_age, study))
    }

    pub fn check_tool(&self, name: &str, action: &Value) -> Result<(), String> {
        if !self.child_active() {
            return Ok(());
        }
        if let Access::Locked { message } = self.access() {
            return Err(self.refuse(AREA_QUOTA, name, message));
        }
        if let Err(refusal) = check_tool_call(name, &action.to_string()) {
            return Err(self.refuse(AREA_TOOL, name, refusal.to_string()));
        }
        let Some(url) = action[URL_KEY]
            .as_str()
            .filter(|_| NAVIGATION_TOOLS.contains(&name))
        else {
            return Ok(());
        };
        match self.check_navigation(url) {
            NavigationVerdict::Deny { message, .. } => Err(message),
            _ => Ok(()),
        }
    }

    pub fn check_navigation(&self, url: &str) -> NavigationVerdict {
        if !self.child_active() {
            return NavigationVerdict::Allow;
        }
        if let Access::Locked { message } = self.access() {
            return NavigationVerdict::Deny {
                message: self.refuse(AREA_QUOTA, url, message),
                request_id: None,
            };
        }
        let policy = self.policy();
        let study_only = policy.study_mode || self.access() == Access::StudyOnly;
        let decision = policy.filter.check_navigation(url, study_only);
        if let FilterDecision::Block { reason, .. } = decision {
            let message = render(NAVIGATION_BLOCKED, &[("reason", &reason)]);
            return NavigationVerdict::Deny {
                message: self.refuse(AREA_NAVIGATION, url, message),
                request_id: None,
            };
        }
        let safe = force_safe_search(url);
        if safe != url {
            return NavigationVerdict::Redirect(safe);
        }
        match decision {
            FilterDecision::NeedsApproval { host } => {
                self.request_site(&host, policy.approval_ttl_secs)
            }
            _ => NavigationVerdict::Allow,
        }
    }

    pub fn check_page_text(&self, text: &str) -> Result<(), String> {
        if !self.child_active() {
            return Ok(());
        }
        let policy = self.policy();
        let study_only = policy.study_mode || self.access() == Access::StudyOnly;
        let scan = scan_page(&policy.filter, text, study_only);
        let FilterDecision::Block { reason, .. } = scan.decision else {
            return Ok(());
        };
        let message = render(PAGE_BLOCKED, &[("reason", &reason)]);
        Err(self.refuse(AREA_PAGE, &reason, message))
    }

    pub fn gate_request(&self, request: &ConsentRequest) -> Option<String> {
        if !self.child_active() || !needs_parent(request) {
            return None;
        }
        let ttl = self.policy().approval_ttl_secs;
        let before = self.queue.all().len();
        let _guard = self.exclusive();
        let gate = gate_child_action(&self.queue, request, ttl, self.now()).ok()?;
        let ChildGate::Wait { request_id } = gate else {
            return None;
        };
        let detail = format!("{} on {}", request.tool, request.host);
        self.note_pending(before, &detail);
        let id = request_id.to_string();
        Some(render(ACTION_PENDING, &[("detail", &detail), ("id", &id)]))
    }

    fn request_site(&self, host: &str, ttl: u64) -> NavigationVerdict {
        let before = self.queue.all().len();
        let _guard = self.exclusive();
        match request_outside_allow_list(&self.queue, host, ttl, self.now()) {
            Ok(ChildGate::Wait { request_id }) => {
                self.note_pending(before, &format!("open site {host}"));
                let id = request_id.to_string();
                NavigationVerdict::Deny {
                    message: render(NAVIGATION_PENDING, &[("host", host), ("id", &id)]),
                    request_id: Some(request_id),
                }
            }
            _ => NavigationVerdict::Allow,
        }
    }

    fn note_pending(&self, queue_len_before: usize, detail: &str) {
        if self.queue.all().len() == queue_len_before {
            return;
        }
        self.activity
            .record(ActivityKind::ApprovalRequested, detail, self.now())
            .ok();
        self.audit.blocked(AREA_GATE);
    }

    fn refuse(&self, area: &str, text: &str, message: String) -> String {
        let line = render(BLOCKED_ACTIVITY, &[("area", area), ("text", text)]);
        self.record_activity(ActivityKind::Blocked, &line);
        self.audit.blocked(area);
        message
    }
}
