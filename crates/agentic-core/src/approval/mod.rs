mod accounts;
mod audit;
mod code_risk;
mod consent_spec;
mod credentials;
mod deobfuscate;
mod gate;
mod glob;
mod hosts;
mod model_judge;
mod outbound_data;
mod permission_rules;
mod risk;
mod smart;
mod smart_gate;
mod store;
mod url_host;

pub use accounts::{AccountPolicy, AccountSites, normalize_site};
pub use audit::{AUDIT_LOG_STAGE, AUDIT_MAX_BYTES, AUDIT_TAIL_BYTES, AuditEntry, AuditLog};
pub use code_risk::{code_execution_risk, command_execution_risk, is_destructive_code};
pub use consent_spec::{ConsentSpec, HostSource, consent_spec};
pub use credentials::{CREDENTIAL_REFUSAL, refuse_credential_entry};
pub use gate::{Approvals, ConsentRequest, GateDecision, Grants};
pub use hosts::{cacheable, can_remember, is_sensitive_host, valid_host};
pub use model_judge::{JUDGE_TIMEOUT, ModelJudge};
pub use outbound_data::{MAX_OUTBOUND_URL_DATA_CHARS, carries_bulk_data};
pub use permission_rules::{PatternRule, PermissionRules, RuleEffect};
pub use risk::{Risk, account_action_risky, is_destructive, page_action_risk};
pub use smart::{
    ApprovalJudge, Verdict, assess_command, build_system_prompt, build_user_prompt, parse_verdict,
    strip_shell_comments,
};
pub use smart_gate::smart_decision;
pub use store::{ApprovalStore, Need, Rule};
pub use url_host::{host_of_url, is_web_url, normalized_host};
