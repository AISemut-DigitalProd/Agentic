use std::fs;

use agentic_core::settings::AppPaths;
use agentic_core::vault::{EgressPolicy, EgressPolicyStore};

const API_KEY: &str = "api_key";
const DB_PASS: &str = "db_pass";
const API_HOST: &str = "api.example.com";
const WILDCARD_HOST: &str = "*.example.org";
const POLICY_FILE_NAME: &str = "egress-policy.json";
const CORRUPT_CONTENTS: &str = "{ not json";

fn hosts(list: &[&str]) -> Vec<String> {
    list.iter().map(|host| host.to_string()).collect()
}

fn store_in(dir: &tempfile::TempDir) -> EgressPolicyStore {
    EgressPolicyStore::at(dir.path().join(POLICY_FILE_NAME))
}

#[test]
fn missing_file_loads_the_empty_policy() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(store_in(&dir).load(), EgressPolicy::default());
}

#[test]
fn corrupt_file_loads_the_empty_policy() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    fs::write(store.path(), CORRUPT_CONTENTS).unwrap();
    assert_eq!(store.load(), EgressPolicy::default());
}

#[test]
fn saved_policy_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let policy = EgressPolicy::default()
        .allow(API_KEY, API_HOST)
        .allow(DB_PASS, WILDCARD_HOST);
    store.save(&policy).unwrap();
    assert_eq!(store.load(), policy);
}

#[test]
fn save_creates_missing_parent_directories() {
    let dir = tempfile::tempdir().unwrap();
    let store = EgressPolicyStore::at(dir.path().join("nested").join(POLICY_FILE_NAME));
    store
        .save(&EgressPolicy::default().allow(API_KEY, API_HOST))
        .unwrap();
    assert!(store.path().exists());
}

#[test]
fn set_hosts_persists_and_replaces() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    store
        .set_hosts(API_KEY, &hosts(&[API_HOST, WILDCARD_HOST]))
        .unwrap();
    store.set_hosts(API_KEY, &hosts(&[API_HOST])).unwrap();
    let loaded = store.load();
    assert!(loaded.is_allowed(API_KEY, API_HOST));
    assert!(!loaded.is_allowed(API_KEY, "x.example.org"));
}

#[test]
fn set_hosts_with_empty_list_removes_the_secret() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    store.set_hosts(API_KEY, &hosts(&[API_HOST])).unwrap();
    store.set_hosts(API_KEY, &[]).unwrap();
    assert!(store.load().rules().is_empty());
}

#[test]
fn revoke_removes_only_the_named_secret() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    store.set_hosts(API_KEY, &hosts(&[API_HOST])).unwrap();
    store.set_hosts(DB_PASS, &hosts(&[API_HOST])).unwrap();
    let remaining = store.revoke(API_KEY).unwrap();
    assert!(!remaining.is_allowed(API_KEY, API_HOST));
    assert!(remaining.is_allowed(DB_PASS, API_HOST));
    assert_eq!(store.load(), remaining);
}

#[test]
fn hosts_are_trimmed_lowercased_and_deduplicated() {
    let mut policy = EgressPolicy::default();
    policy.set_hosts(API_KEY, &hosts(&["  API.Example.COM ", API_HOST, ""]));
    assert_eq!(policy.rules()[API_KEY], vec![API_HOST.to_string()]);
}

#[test]
fn policy_serializes_as_a_plain_map() {
    let policy = EgressPolicy::default().allow(API_KEY, API_HOST);
    let value = serde_json::to_value(&policy).unwrap();
    assert_eq!(value[API_KEY][0], API_HOST);
    let parsed: EgressPolicy = serde_json::from_value(value).unwrap();
    assert_eq!(parsed, policy);
}

#[test]
fn app_paths_expose_the_policy_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(dir.path());
    assert_eq!(
        paths.egress_policy_file(),
        paths.data_dir.join(POLICY_FILE_NAME)
    );
}
