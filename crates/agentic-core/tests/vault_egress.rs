use std::io;
use std::sync::{Arc, Mutex};

use agentic_core::settings::Secrets;
use agentic_core::vault::{
    EgressError, EgressPolicy, EgressSwapper, FillPlan, LoginForm, SecretBackend, Vault,
    VaultCredentialSource, placeholder_for,
};

const API_KEY: &str = "api_key";
const USER_NAME: &str = "site_user";
const USER_PASS: &str = "site_pass";
const API_SECRET: &str = "sk-real-api-secret-1234";
const USER_SECRET: &str = "alice@example.com";
const PASS_SECRET: &str = "hunter2-real-password";
const API_HOST: &str = "api.example.com";
const LOGIN_HOST: &str = "login.example.com";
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

fn swapper() -> EgressSwapper {
    let mut secrets = Secrets::default();
    secrets.set(API_KEY.into(), API_SECRET.into());
    secrets.set(USER_NAME.into(), USER_SECRET.into());
    secrets.set(USER_PASS.into(), PASS_SECRET.into());
    let vault = Vault::new(
        Some(Box::new(MemoryBackend::default())),
        Box::new(MemoryBackend::default()),
    );
    vault.save(&secrets).unwrap();
    let policy = EgressPolicy::default()
        .allow(API_KEY, API_HOST)
        .allow(USER_NAME, LOGIN_HOST)
        .allow(USER_PASS, "*.example.com");
    EgressSwapper::new(
        Arc::new(VaultCredentialSource::new(Arc::new(vault))),
        policy,
    )
}

fn login_form(host: &str) -> LoginForm {
    LoginForm {
        host: host.into(),
        username_selector: "#user".into(),
        username_secret: USER_NAME.into(),
        password_selector: "#pass".into(),
        password_secret: USER_PASS.into(),
    }
}

#[test]
fn placeholder_is_deterministic_and_hides_the_secret() {
    let first = placeholder_for(API_KEY);
    assert_eq!(first, placeholder_for(API_KEY));
    assert_ne!(first, placeholder_for(USER_NAME));
    assert!(!first.contains(API_SECRET));
}

#[test]
fn swaps_placeholder_for_allowlisted_host() {
    let text = format!("Bearer {}", placeholder_for(API_KEY));
    let swapped = swapper().swap_text(API_HOST, &text).unwrap();
    assert_eq!(swapped, format!("Bearer {API_SECRET}"));
}

#[test]
fn refuses_swap_for_other_host() {
    let text = placeholder_for(API_KEY);
    let error = swapper().swap_text(EVIL_HOST, &text).unwrap_err();
    assert_eq!(
        error,
        EgressError::HostNotAllowed {
            secret: API_KEY.into(),
            host: EVIL_HOST.into()
        }
    );
}

#[test]
fn text_without_placeholders_passes_through() {
    assert_eq!(swapper().swap_text(EVIL_HOST, "plain").unwrap(), "plain");
}

#[test]
fn host_match_is_case_insensitive_and_wildcard_needs_subdomain() {
    let swapper = swapper();
    let text = placeholder_for(USER_PASS);
    assert!(swapper.swap_text("Deep.Example.COM", &text).is_ok());
    assert!(swapper.swap_text("example.com", &text).is_err());
    assert!(swapper.swap_text("badexample.com", &text).is_err());
}

#[test]
fn headers_and_urls_are_swapped() {
    let swapper = swapper();
    let headers = vec![("Authorization".to_string(), placeholder_for(API_KEY))];
    let swapped = swapper.swap_headers(API_HOST, &headers).unwrap();
    assert_eq!(swapped[0].1, API_SECRET);
    let url = format!("https://{API_HOST}/v1?key={}", placeholder_for(API_KEY));
    assert!(swapper.swap_url(&url).unwrap().ends_with(API_SECRET));
    let bad = format!("https://{EVIL_HOST}/?k={}", placeholder_for(API_KEY));
    assert!(swapper.swap_url(&bad).is_err());
    assert_eq!(swapper.swap_url("not a url"), Err(EgressError::InvalidUrl));
}

#[test]
fn response_redacts_real_secrets_to_placeholders() {
    let body = format!("echo {API_SECRET} and {PASS_SECRET}");
    let redacted = swapper().redact_response(&body);
    assert!(!redacted.contains(API_SECRET));
    assert!(!redacted.contains(PASS_SECRET));
    assert!(redacted.contains(&placeholder_for(API_KEY)));
    assert!(redacted.contains(&placeholder_for(USER_PASS)));
}

#[test]
fn missing_secret_is_reported() {
    let vault = Vault::new(None, Box::new(MemoryBackend::default()));
    let source = VaultCredentialSource::new(Arc::new(vault));
    let policy = EgressPolicy::default().allow(API_KEY, API_HOST);
    let swapper = EgressSwapper::new(Arc::new(source), policy);
    let error = swapper
        .swap_text(API_HOST, &placeholder_for(API_KEY))
        .unwrap_err();
    assert_eq!(
        error,
        EgressError::SecretUnavailable {
            secret: API_KEY.into()
        }
    );
}

#[test]
fn fill_plan_observation_holds_only_placeholders() {
    let swapper = swapper();
    let plan = FillPlan::for_login(&login_form(LOGIN_HOST), &swapper).unwrap();
    let observation = plan.observation();
    assert!(observation.contains("#user"));
    assert!(observation.contains(&placeholder_for(USER_PASS)));
    assert!(!observation.contains(USER_SECRET));
    assert!(!observation.contains(PASS_SECRET));
}

#[test]
fn bridge_resolves_plan_values_and_debug_hides_them() {
    let swapper = swapper();
    let plan = FillPlan::for_login(&login_form(LOGIN_HOST), &swapper).unwrap();
    let fills = plan.resolve(LOGIN_HOST, &swapper).unwrap();
    assert_eq!(fills[0].value(), USER_SECRET);
    assert_eq!(fills[1].value(), PASS_SECRET);
    assert!(!format!("{fills:?}").contains(PASS_SECRET));
}

#[test]
fn fill_plan_refused_for_wrong_host_at_plan_and_resolve() {
    let swapper = swapper();
    assert!(FillPlan::for_login(&login_form(EVIL_HOST), &swapper).is_err());
    let plan = FillPlan::for_login(&login_form(LOGIN_HOST), &swapper).unwrap();
    assert!(plan.resolve(EVIL_HOST, &swapper).is_err());
}
