use agentic_core::approval::ApprovalStore;
use agentic_core::mcp::webmcp::{
    Consent, REGISTER_TOOL, consent_js, is_app_page, remember_site_consent, site_consent,
    webmcp_flag_on,
};
use tempfile::TempDir;

const SITE: &str = "https://shop.example.com/cart";

fn store(dir: &TempDir) -> ApprovalStore {
    ApprovalStore::at(dir.path().join("approvals.json"))
}

#[test]
fn flag_is_off_unless_explicitly_enabled() {
    assert!(!webmcp_flag_on(None));
    assert!(!webmcp_flag_on(Some("0")));
    assert!(webmcp_flag_on(Some("1")));
    assert!(webmcp_flag_on(Some(" On ")));
}

#[test]
fn app_pages_are_always_allowed() {
    let dir = TempDir::new().unwrap();
    let url = "tauri://localhost/selftest/webmcp.html";
    assert!(is_app_page(url));
    assert_eq!(site_consent(&store(&dir), url, false), Consent::Allowed);
}

#[test]
fn sites_are_denied_while_the_flag_is_off() {
    let dir = TempDir::new().unwrap();
    assert_eq!(site_consent(&store(&dir), SITE, false), Consent::Denied);
}

#[test]
fn first_registration_asks_then_remembers_the_answer() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    assert_eq!(site_consent(&store, SITE, true), Consent::Ask);
    remember_site_consent(&store, SITE, true).unwrap();
    assert_eq!(site_consent(&store, SITE, true), Consent::Allowed);
    let rule = store.rules().into_iter().next().unwrap();
    assert_eq!(
        (rule.tool.as_str(), rule.host.as_str()),
        (REGISTER_TOOL, "shop.example.com")
    );
    remember_site_consent(&store, SITE, false).unwrap();
    assert_eq!(site_consent(&store, SITE, true), Consent::Denied);
}

#[test]
fn local_hosts_remember_for_the_session_only() {
    let dir = TempDir::new().unwrap();
    let store = store(&dir);
    let url = "http://localhost:8123/fixture.html";
    remember_site_consent(&store, url, true).unwrap();
    assert_eq!(site_consent(&store, url, true), Consent::Allowed);
    assert!(store.rules().is_empty());
}

#[test]
fn consent_script_targets_the_polyfill() {
    assert!(consent_js(true).contains("__agenticWebMCP.consent(true)"));
}

#[test]
fn register_rules_are_cacheable_for_real_hosts() {
    assert!(agentic_core::approval::cacheable(
        REGISTER_TOOL,
        "shop.example.com"
    ));
    assert!(!agentic_core::approval::cacheable(
        REGISTER_TOOL,
        "localhost"
    ));
}
