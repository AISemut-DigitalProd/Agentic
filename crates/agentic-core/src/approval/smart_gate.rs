use super::gate::GateDecision;
use super::risk::Risk;
use super::smart::{ApprovalJudge, Verdict, assess_command};

pub fn smart_decision(
    judge: &dyn ApprovalJudge,
    risk: Risk,
    command: &str,
    description: &str,
    operator_policy: &str,
) -> GateDecision {
    if risk == Risk::External || command.trim().is_empty() {
        return GateDecision::Ask;
    }
    match assess_command(judge, command, description, operator_policy) {
        Verdict::Approve => GateDecision::Allow,
        Verdict::Deny | Verdict::Escalate => GateDecision::Ask,
    }
}
