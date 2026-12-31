use agentic_core::approval::{Approvals, ConsentRequest, GateDecision, Grants, Risk};
use agentic_core::settings::AppPaths;
use tempfile::tempdir;

const LISTED_HOST: &str = "bank.example.test";
const UNLISTED_HOST: &str = "other.example.test";
const CLICK: &str = "click";

fn approvals_with_list(root: &std::path::Path, auto_allow: bool) -> Approvals {
    let approvals = Approvals::from_paths(&AppPaths::at(root), auto_allow);
    approvals.accounts.add(LISTED_HOST).unwrap();
    approvals
}

fn request(risk: Risk, host: &str) -> ConsentRequest {
    ConsentRequest {
        risk,
        tool: CLICK.into(),
        host: host.into(),
    }
}

fn decide(approvals: &Approvals, grants: &mut Grants, risk: Risk, host: &str) -> GateDecision {
    approvals.decide(grants, &request(risk, host), None)
}

#[test]
fn reads_are_allowed_on_unlisted_sites() {
    let dir = tempdir().unwrap();
    let approvals = approvals_with_list(dir.path(), false);
    let decision = decide(
        &approvals,
        &mut Grants::default(),
        Risk::Read,
        UNLISTED_HOST,
    );
    assert_eq!(decision, GateDecision::Allow);
}

#[test]
fn unlisted_writes_ask_even_with_allow_all() {
    let dir = tempdir().unwrap();
    let approvals = approvals_with_list(dir.path(), true);
    let mut grants = Grants {
        allow_all: true,
        ..Grants::default()
    };
    let decision = decide(&approvals, &mut grants, Risk::Write, UNLISTED_HOST);
    assert_eq!(decision, GateDecision::Ask);
}

#[test]
fn listed_writes_follow_the_normal_flow() {
    let dir = tempdir().unwrap();
    let approvals = approvals_with_list(dir.path(), false);
    let asked = decide(&approvals, &mut Grants::default(), Risk::Write, LISTED_HOST);
    assert_eq!(asked, GateDecision::Ask);
    let mut grants = Grants {
        allow_all: true,
        ..Grants::default()
    };
    let allowed = decide(&approvals, &mut grants, Risk::Write, LISTED_HOST);
    assert_eq!(allowed, GateDecision::Allow);
}

#[test]
fn risky_actions_on_listed_sites_always_ask() {
    let dir = tempdir().unwrap();
    let approvals = approvals_with_list(dir.path(), true);
    let mut grants = Grants {
        allow_all: true,
        ..Grants::default()
    };
    let decision = decide(&approvals, &mut grants, Risk::External, LISTED_HOST);
    assert_eq!(decision, GateDecision::Ask);
}

#[test]
fn risky_action_can_still_be_allowed_once() {
    let dir = tempdir().unwrap();
    let approvals = approvals_with_list(dir.path(), true);
    let mut grants = Grants {
        allow_once: Some((CLICK.into(), LISTED_HOST.into())),
        ..Grants::default()
    };
    let decision = decide(&approvals, &mut grants, Risk::External, LISTED_HOST);
    assert_eq!(decision, GateDecision::Allow);
    let again = decide(&approvals, &mut grants, Risk::External, LISTED_HOST);
    assert_eq!(again, GateDecision::Ask);
}

#[test]
fn empty_list_keeps_existing_behaviour() {
    let dir = tempdir().unwrap();
    let approvals = Approvals::from_paths(&AppPaths::at(dir.path()), false);
    let write = decide(
        &approvals,
        &mut Grants::default(),
        Risk::Write,
        UNLISTED_HOST,
    );
    assert_eq!(write, GateDecision::Ask);
    let mut grants = Grants {
        allow_all: true,
        ..Grants::default()
    };
    let allowed = decide(&approvals, &mut grants, Risk::Write, UNLISTED_HOST);
    assert_eq!(allowed, GateDecision::Allow);
}
