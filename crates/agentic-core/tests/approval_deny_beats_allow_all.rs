use agentic_core::approval::{
    ApprovalStore, Approvals, ConsentRequest, GateDecision, Grants, Risk,
};
use tempfile::tempdir;

const HOST: &str = "example.com";
const TOOL: &str = "browser.click";
const DENY_RULE: &str =
    r#"{"rules":[{"tool":"browser.click","host":"example.com","allow":false}]}"#;

fn request(risk: Risk) -> ConsentRequest {
    ConsentRequest {
        risk,
        tool: TOOL.to_string(),
        host: HOST.to_string(),
    }
}

fn approvals_with_deny_rule(auto_allow: bool) -> (Approvals, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let path = dir.path().join("approvals.json");
    std::fs::write(&path, DENY_RULE).unwrap();
    let approvals = Approvals {
        store: ApprovalStore::at(path),
        auto_allow,
        ..Approvals::default()
    };
    (approvals, dir)
}

#[test]
fn deny_rule_beats_auto_allow() {
    let (approvals, _dir) = approvals_with_deny_rule(true);
    let decision = approvals.decide(&mut Grants::default(), &request(Risk::Write), None);
    assert_eq!(decision, GateDecision::Ask);
}

#[test]
fn deny_rule_beats_run_wide_allow_all() {
    let (approvals, _dir) = approvals_with_deny_rule(false);
    let mut grants = Grants {
        allow_all: true,
        ..Grants::default()
    };
    assert_eq!(
        approvals.decide(&mut grants, &request(Risk::Write), None),
        GateDecision::Ask
    );
}

#[test]
fn deny_rule_beats_run_wide_tool_grant() {
    let (approvals, _dir) = approvals_with_deny_rule(false);
    let mut grants = Grants::default();
    grants.allow_tools.insert(TOOL.to_string());
    assert_eq!(
        approvals.decide(&mut grants, &request(Risk::External), None),
        GateDecision::Ask
    );
}

#[test]
fn auto_allow_still_applies_without_a_deny_rule() {
    let approvals = Approvals {
        auto_allow: true,
        ..Approvals::default()
    };
    let decision = approvals.decide(&mut Grants::default(), &request(Risk::Write), None);
    assert_eq!(decision, GateDecision::Allow);
}
