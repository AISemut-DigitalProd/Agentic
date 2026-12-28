use std::env;

use agentic_core::safety::{app_env_names, inherited_child_env};

const PROVIDER_KEY: &str = "SOME_PROVIDER_API_KEY";
const APP_KEY: &str = "AGENTIC_API_KEY";

#[test]
fn child_processes_get_only_the_basic_session_environment() {
    unsafe {
        env::set_var(PROVIDER_KEY, "value");
        env::set_var(APP_KEY, "value");
        env::set_var("HOME", "/home/someone");
    }
    let inherited = inherited_child_env();
    let names: Vec<&str> = inherited.iter().map(|(name, _)| name.as_str()).collect();
    assert!(names.contains(&"HOME"));
    assert!(!names.contains(&PROVIDER_KEY));
    assert!(!names.contains(&APP_KEY));
    assert!(app_env_names().contains(&APP_KEY.to_string()));
    assert!(!app_env_names().contains(&PROVIDER_KEY.to_string()));
}
