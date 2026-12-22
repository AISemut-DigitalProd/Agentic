mod audit;
mod consent_spec;
mod gate;
mod hosts;
mod risk;
mod smart;
mod smart_gate;
mod store;
mod url_host;

pub use audit::{AUDIT_LOG_STAGE, AUDIT_MAX_BYTES, AUDIT_TAIL_BYTES, AuditEntry, AuditLog};
pub use consent_spec::{ConsentSpec, HostSource, consent_spec};
pub use gate::{Approvals, ConsentRequest, GateDecision, Grants};
pub use hosts::{cacheable, can_remember, is_sensitive_host, valid_host};
pub use risk::{Risk, is_destructive, page_action_risk};
pub use smart::{
    ApprovalJudge, Verdict, assess_command, build_system_prompt, build_user_prompt, parse_verdict,
    strip_shell_comments,
};
pub use smart_gate::smart_decision;
pub use store::{ApprovalStore, Need, Rule};
pub use url_host::{host_of_url, is_web_url};
