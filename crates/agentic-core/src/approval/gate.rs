use std::collections::BTreeSet;
use std::time::Instant;

use super::accounts::{AccountPolicy, AccountSites};
use super::audit::{AuditEntry, AuditLog};
use super::permission_rules::{PermissionRules, RuleEffect};
use super::risk::Risk;
use super::store::{ApprovalStore, Need};
use crate::settings::AppPaths;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsentRequest {
    pub risk: Risk,
    pub tool: String,
    pub host: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grants {
    pub allow_once: Option<(String, String)>,
    pub allow_all: bool,
    pub allow_tools: BTreeSet<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    Ask,
}

#[derive(Debug, Clone, Default)]
pub struct Approvals {
    pub store: ApprovalStore,
    pub audit: AuditLog,
    pub accounts: AccountSites,
    pub rules: PermissionRules,
    pub auto_allow: bool,
    pub headless: bool,
}

impl Approvals {
    pub fn from_paths(paths: &AppPaths, auto_allow: bool) -> Self {
        Self {
            store: ApprovalStore::at(paths.approvals_file()),
            audit: AuditLog::at(paths.audit_file()),
            accounts: AccountSites::at(paths.accounts_file()),
            rules: PermissionRules::load(&paths.permissions_file()),
            auto_allow,
            headless: false,
        }
    }

    pub fn headless(mut self) -> Self {
        self.headless = true;
        self
    }

    pub fn decide(
        &self,
        grants: &mut Grants,
        request: &ConsentRequest,
        effect: Option<RuleEffect>,
    ) -> GateDecision {
        let started = Instant::now();
        let once = grants
            .allow_once
            .take()
            .is_some_and(|(tool, host)| tool == request.tool && host == request.host);
        let (approved, decision) = if once {
            (true, GateDecision::Allow)
        } else if self.permits(grants, request, effect) {
            (false, GateDecision::Allow)
        } else {
            (false, GateDecision::Ask)
        };
        self.audit.record(AuditEntry {
            tool: &request.tool,
            risk: request.risk,
            approved,
            ok: decision == GateDecision::Allow,
            elapsed: started.elapsed(),
        });
        decision
    }

    fn permits(
        &self,
        grants: &Grants,
        request: &ConsentRequest,
        effect: Option<RuleEffect>,
    ) -> bool {
        if effect == Some(RuleEffect::Ask) {
            return false;
        }
        if request.risk != Risk::Read && self.store.denies(&request.tool, &request.host) {
            return false;
        }
        match self.accounts.policy(&request.host, request.risk) {
            AccountPolicy::AlwaysAsk => false,
            AccountPolicy::StrictWrite => self.is_auto(request),
            AccountPolicy::Standard => {
                run_grant_covers(grants, request)
                    || self.auto_allow
                    || self.is_auto(request)
                    || rule_allows(request, effect)
            }
        }
    }

    fn is_auto(&self, request: &ConsentRequest) -> bool {
        self.store.need(request.risk, &request.tool, &request.host) == Need::Auto
    }
}

fn run_grant_covers(grants: &Grants, request: &ConsentRequest) -> bool {
    match request.risk {
        Risk::External => grants.allow_tools.contains(&request.tool),
        Risk::Read | Risk::Write => grants.allow_all,
    }
}

fn rule_allows(request: &ConsentRequest, effect: Option<RuleEffect>) -> bool {
    effect == Some(RuleEffect::Allow) && request.risk != Risk::External
}
