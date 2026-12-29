use agentic_core::approval::{
    ConsentSpec, HostSource, Risk, cacheable, can_remember, consent_spec, is_sensitive_host,
};
use serde_json::{Value, json};

fn spec_of(name: &str, action: Value) -> Option<ConsentSpec> {
    consent_spec(name, &action)
}

fn risk_of(name: &str, action: Value) -> Option<Risk> {
    spec_of(name, action).map(|spec| spec.risk)
}

#[test]
fn read_only_tools_need_no_consent() {
    for name in [
        "list_tabs",
        "web_search",
        "read_file",
        "assert",
        "plan",
        "mcp_tools",
    ] {
        assert_eq!(risk_of(name, json!({})), None, "{name}");
    }
}

#[test]
fn page_actions_follow_levels() {
    assert_eq!(risk_of("scroll", json!({})), Some(Risk::Read));
    assert_eq!(risk_of("hover", json!({"ref":"e1"})), Some(Risk::Read));
    assert_eq!(risk_of("click", json!({"ref":"e1"})), Some(Risk::Write));
    assert_eq!(risk_of("eval_js", json!({})), Some(Risk::External));
    assert_eq!(risk_of("batch", json!({})), Some(Risk::External));
    let spec = spec_of("type", json!({"ref":"e2"})).unwrap();
    assert_eq!(spec.tool, "browser.type");
    assert_eq!(spec.host, HostSource::Page);
}

#[test]
fn destructive_page_actions_are_external() {
    assert_eq!(
        risk_of("click", json!({"text":"Checkout now"})),
        Some(Risk::External)
    );
    assert_eq!(
        risk_of("click", json!({"selector":"#hapus-akun"})),
        Some(Risk::External)
    );
}

#[test]
fn schedule_and_delegate_are_not_read_only() {
    assert_eq!(risk_of("schedule", json!({"op":"list"})), None);
    assert_eq!(risk_of("schedule", json!({"op":"add"})), Some(Risk::Write));
    assert_eq!(
        risk_of("schedule", json!({"op":"remove"})),
        Some(Risk::Write)
    );
    assert_eq!(risk_of("delegate_task", json!({})), Some(Risk::External));
}

#[test]
fn memory_edits_and_skill_patches_need_consent() {
    assert_eq!(risk_of("memory", json!({"op":"add"})), None);
    assert_eq!(
        risk_of("memory", json!({"op":"replace"})),
        Some(Risk::Write)
    );
    assert_eq!(risk_of("memory", json!({"op":"remove"})), Some(Risk::Write));
    assert_eq!(risk_of("patch_skill", json!({})), Some(Risk::Write));
    assert_eq!(risk_of("evolve_skill", json!({})), Some(Risk::Write));
}

#[test]
fn system_and_code_tools_use_fixed_hosts() {
    let python = spec_of("execute_python", json!({})).unwrap();
    assert_eq!(python.tool, "python.execute");
    assert_eq!(python.host, HostSource::Fixed("session"));
    let mouse = spec_of("desktop_click", json!({})).unwrap();
    assert_eq!(
        (mouse.risk, mouse.tool.as_str()),
        (Risk::External, "desktop.mouse")
    );
    let navigate = spec_of("navigate", json!({"url":"https://x.dev"})).unwrap();
    assert_eq!(navigate.host, HostSource::ActionUrl);
}

#[test]
fn mcp_resources_and_prompts_ask_despite_read_only_label() {
    let resource = spec_of("mcp_resource", json!({"server":"fs","uri":"a"})).unwrap();
    assert_eq!(
        (resource.risk, resource.tool.as_str()),
        (Risk::External, "mcp.fs.resource")
    );
    let prompt = spec_of("mcp_prompt", json!({"server":"fs"})).unwrap();
    assert_eq!(prompt.tool, "mcp.fs.prompt");
}

#[test]
fn mcp_labels_carry_server_and_tool() {
    let call = spec_of("mcp", json!({"server":"fs","tool":"read"})).unwrap();
    assert_eq!(
        (call.risk, call.tool.as_str()),
        (Risk::External, "mcp.fs.read")
    );
    let site = spec_of("webmcp", json!({"tool":"order"})).unwrap();
    assert_eq!(site.tool, "webmcp.order");
}

#[test]
fn sensitive_hosts_are_detected() {
    assert!(is_sensitive_host("klikbca.com"));
    assert!(is_sensitive_host("accounts.google.com"));
    assert!(is_sensitive_host("LOGIN.example.com"));
    assert!(is_sensitive_host("app.shopeepay.co.id"));
    assert!(is_sensitive_host("www.binance.com"));
    assert!(is_sensitive_host("myaccount.example.com"));
    assert!(!is_sensitive_host("example.com"));
    assert!(!is_sensitive_host(""));
}

#[test]
fn only_plain_browser_writes_on_safe_hosts_are_rememberable() {
    assert!(can_remember(Risk::Write, "browser.click", "example.test"));
    assert!(!can_remember(
        Risk::External,
        "browser.click",
        "example.test"
    ));
    assert!(!can_remember(Risk::Write, "browser.click", "bank.test"));
    assert!(!can_remember(
        Risk::Write,
        "browser.navigate",
        "example.test"
    ));
    assert!(!cacheable("browser.click", "localhost"));
    for (tool, host) in [("python.execute", "session"), ("rust.execute", "local")] {
        assert!(!can_remember(Risk::Write, tool, host), "{tool}");
    }
}

#[test]
fn ask_cli_agent_always_needs_external_consent() {
    let spec = spec_of("ask_cli_agent", json!({"agent":"claude","prompt":"hi"})).unwrap();
    assert_eq!(spec.risk, Risk::External);
    assert_eq!(spec.tool, "agent.ask_cli_agent");
}
