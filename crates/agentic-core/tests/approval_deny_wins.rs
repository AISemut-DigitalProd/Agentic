use agentic_core::approval::{ApprovalStore, Need, Risk};
use tempfile::tempdir;

const HOST: &str = "example.com";
const TOOL: &str = "browser.click";

struct Case {
    name: &'static str,
    rules: &'static str,
    expected: Need,
}

const CASES: [Case; 4] = [
    Case {
        name: "allow alone grants",
        rules: r#"{"rules":[{"tool":"browser.click","host":"example.com","allow":true}]}"#,
        expected: Need::Auto,
    },
    Case {
        name: "deny alone asks",
        rules: r#"{"rules":[{"tool":"browser.click","host":"example.com","allow":false}]}"#,
        expected: Need::Ask,
    },
    Case {
        name: "deny after allow wins",
        rules: r#"{"rules":[{"tool":"browser.click","host":"example.com","allow":true},{"tool":"browser.click","host":"example.com","allow":false}]}"#,
        expected: Need::Ask,
    },
    Case {
        name: "deny before allow wins",
        rules: r#"{"rules":[{"tool":"browser.click","host":"example.com","allow":false},{"tool":"browser.click","host":"example.com","allow":true}]}"#,
        expected: Need::Ask,
    },
];

#[test]
fn deny_rule_outranks_allow_rule_for_the_same_action() {
    for case in CASES {
        let dir = tempdir().unwrap();
        let path = dir.path().join("approvals.json");
        std::fs::write(&path, case.rules).unwrap();
        let store = ApprovalStore::at(path);
        assert_eq!(
            store.need(Risk::Write, TOOL, HOST),
            case.expected,
            "{}",
            case.name
        );
    }
}

#[test]
fn deny_rule_does_not_affect_other_hosts() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("approvals.json");
    std::fs::write(
        &path,
        r#"{"rules":[{"tool":"browser.click","host":"other.test","allow":false},{"tool":"browser.click","host":"example.com","allow":true}]}"#,
    )
    .unwrap();
    let store = ApprovalStore::at(path);
    assert_eq!(store.need(Risk::Write, TOOL, HOST), Need::Auto);
}
