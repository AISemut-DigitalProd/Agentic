use agentic_core::script_rpc::{allowlisted_tools, tool_policy};
use agentic_core::tool_registry::ToolRegistry;

#[test]
fn every_allowlisted_tool_is_registered() {
    let registry = ToolRegistry::builtin();
    for name in allowlisted_tools() {
        assert!(
            registry.get(name).is_some(),
            "{name} is not a registered tool"
        );
        assert!(tool_policy(name).is_some(), "{name} has no policy");
    }
}

#[test]
fn run_script_cannot_call_itself() {
    assert!(tool_policy("run_script").is_none());
}
