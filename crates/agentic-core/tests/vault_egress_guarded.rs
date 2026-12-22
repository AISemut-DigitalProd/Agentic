use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use agentic_core::settings::{AppPaths, Secrets};
use agentic_core::vault::{
    EgressHub, EgressPolicy, EgressPolicyStore, EgressSwapper, SecretBackend, Vault,
    VaultCredentialSource, guarded_report, placeholder_for, secret_variants,
};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};

const API_KEY: &str = "api_key";
const API_SECRET: &str = "sk-real/secret+value=1234";
const API_HOST: &str = "api.example.com";
const EVIL_HOST: &str = "evil.test";

#[derive(Default)]
struct MemoryBackend(Mutex<Option<String>>);

impl SecretBackend for MemoryBackend {
    fn read(&self) -> io::Result<Option<String>> {
        Ok(self.0.lock().unwrap().clone())
    }

    fn write(&self, contents: &str) -> io::Result<()> {
        *self.0.lock().unwrap() = Some(contents.to_string());
        Ok(())
    }

    fn clear(&self) -> io::Result<()> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

fn fake_vault() -> Arc<Vault> {
    let mut secrets = Secrets::default();
    secrets.set(API_KEY.into(), API_SECRET.into());
    let vault = Vault::new(
        Some(Box::new(MemoryBackend::default())),
        Box::new(MemoryBackend::default()),
    );
    vault.save(&secrets).unwrap();
    Arc::new(vault)
}

fn swapper() -> EgressSwapper {
    EgressSwapper::new(
        Arc::new(VaultCredentialSource::new(fake_vault())),
        EgressPolicy::default().allow(API_KEY, API_HOST),
    )
}

fn url_on(host: &str) -> String {
    format!("https://{host}/v1?token={}", placeholder_for(API_KEY))
}

#[test]
fn variants_cover_base64_and_url_encoding() {
    let variants = secret_variants(API_SECRET);
    assert!(variants.contains(&API_SECRET.to_string()));
    assert!(variants.contains(&STANDARD.encode(API_SECRET)));
    assert!(variants.contains(&URL_SAFE_NO_PAD.encode(API_SECRET)));
    assert!(variants.contains(&"sk-real%2Fsecret%2Bvalue%3D1234".to_string()));
    assert!(secret_variants("").is_empty());
}

#[test]
fn redaction_hides_encoded_secrets() {
    let swapper = swapper();
    let leaked = format!(
        "raw {API_SECRET} b64 {} url {}",
        STANDARD.encode(API_SECRET),
        "sk-real%2Fsecret%2Bvalue%3D1234"
    );
    let redacted = swapper.redact_response(&leaked);
    assert!(!redacted.contains(API_SECRET));
    assert!(!redacted.contains(&STANDARD.encode(API_SECRET)));
    assert!(!redacted.contains("%2Fsecret"));
    assert!(redacted.contains(&placeholder_for(API_KEY)));
}

#[tokio::test]
async fn disallowed_host_never_reaches_the_fetch() {
    let fetched = Arc::new(AtomicBool::new(false));
    let flag = fetched.clone();
    let report = guarded_report(&swapper(), &url_on(EVIL_HOST), |_| async move {
        flag.store(true, Ordering::SeqCst);
        Ok(String::new())
    })
    .await;
    assert!(!fetched.load(Ordering::SeqCst));
    assert!(!report.contains(API_SECRET));
    assert!(report.contains("error"));
}

#[tokio::test]
async fn allowed_host_gets_the_real_secret_but_report_hides_it() {
    let report = guarded_report(&swapper(), &url_on(API_HOST), |target| async move {
        assert!(target.contains("sk-real"));
        Ok(format!("echo {target}"))
    })
    .await;
    assert!(!report.contains("sk-real"));
    assert!(report.contains(&placeholder_for(API_KEY)));
}

#[tokio::test]
async fn fetch_errors_are_redacted() {
    let report = guarded_report(&swapper(), &url_on(API_HOST), |_| async move {
        Err(format!("refused for {API_SECRET}"))
    })
    .await;
    assert!(!report.contains(API_SECRET));
}

fn leaks_secret(hub: &EgressHub, url: &str) -> bool {
    hub.swapper()
        .swap_url(url)
        .is_ok_and(|swapped| swapped.contains("sk-real"))
}

#[test]
fn hub_reflects_policy_changes_in_the_swapper() {
    let dir = tempfile::tempdir().unwrap();
    let store = EgressPolicyStore::at(AppPaths::at(dir.path()).egress_policy_file());
    let hub = EgressHub::new(fake_vault(), store);
    let url = url_on(API_HOST);
    assert!(!leaks_secret(&hub, &url));
    hub.set_hosts(API_KEY, &[API_HOST.to_string()]).unwrap();
    assert!(hub.rules().contains_key(API_KEY));
    assert!(hub.swapper().swap_url(&url).unwrap().contains("sk-real"));
    hub.revoke(API_KEY).unwrap();
    assert!(hub.rules().is_empty());
    assert!(!leaks_secret(&hub, &url));
}
