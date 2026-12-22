use agentic_core::approval::{AccountPolicy, AccountSites, Risk, normalize_site};
use serde_json::json;
use tempfile::tempdir;

const BANK_HOST: &str = "bank.example.test";

fn sites_in(dir: &std::path::Path) -> AccountSites {
    AccountSites::at(dir.join("accounts.json"))
}

#[test]
fn added_sites_persist_across_instances() {
    let dir = tempdir().unwrap();
    sites_in(dir.path()).add(BANK_HOST).unwrap();
    assert_eq!(sites_in(dir.path()).sites(), [BANK_HOST]);
}

#[test]
fn adding_twice_keeps_one_entry() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    sites.add(BANK_HOST).unwrap();
    sites.add("BANK.example.test").unwrap();
    assert_eq!(sites.sites().len(), 1);
}

#[test]
fn removing_a_site_unlists_it() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    sites.add(BANK_HOST).unwrap();
    sites.remove(BANK_HOST).unwrap();
    assert!(!sites.is_listed(BANK_HOST));
}

#[test]
fn subdomains_of_a_listed_site_are_listed() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    sites.add("example.test").unwrap();
    assert!(sites.is_listed("www.example.test"));
    assert!(!sites.is_listed("badexample.test"));
}

#[test]
fn invalid_hosts_are_rejected() {
    let dir = tempdir().unwrap();
    assert!(sites_in(dir.path()).add("not a host!").is_err());
    assert!(sites_in(dir.path()).sites().is_empty());
}

#[test]
fn urls_normalize_to_their_host() {
    assert_eq!(
        normalize_site("https://Bank.Example.test/login?x=1"),
        BANK_HOST
    );
    assert_eq!(normalize_site("  Bank.Example.test/ "), BANK_HOST);
}

#[test]
fn listed_external_always_asks() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    sites.add(BANK_HOST).unwrap();
    assert_eq!(
        sites.policy(BANK_HOST, Risk::External),
        AccountPolicy::AlwaysAsk
    );
    assert_eq!(
        sites.policy(BANK_HOST, Risk::Write),
        AccountPolicy::Standard
    );
    assert_eq!(sites.policy(BANK_HOST, Risk::Read), AccountPolicy::Standard);
}

#[test]
fn unlisted_writes_are_strict_only_when_a_list_exists() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    assert_eq!(
        sites.policy("other.test", Risk::Write),
        AccountPolicy::Standard
    );
    sites.add(BANK_HOST).unwrap();
    assert_eq!(
        sites.policy("other.test", Risk::Write),
        AccountPolicy::StrictWrite
    );
    assert_eq!(
        sites.policy("other.test", Risk::Read),
        AccountPolicy::Standard
    );
}

#[test]
fn risky_words_escalate_writes_on_listed_sites_only() {
    let dir = tempdir().unwrap();
    let sites = sites_in(dir.path());
    sites.add(BANK_HOST).unwrap();
    let pay = json!({"action": "click", "text": "Bayar sekarang"});
    let plain = json!({"action": "click", "text": "Next"});
    assert_eq!(sites.escalate(Risk::Write, BANK_HOST, &pay), Risk::External);
    assert_eq!(sites.escalate(Risk::Write, BANK_HOST, &plain), Risk::Write);
    assert_eq!(sites.escalate(Risk::Write, "other.test", &pay), Risk::Write);
}
