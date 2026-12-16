use app::bridge::intercepts;

#[test]
fn only_the_agent_tab_during_a_run_is_intercepted() {
    assert!(intercepts(true, true));
    assert!(!intercepts(false, true));
    assert!(!intercepts(true, false));
    assert!(!intercepts(false, false));
}
