#[cfg(target_os = "macos")]
mod macos_tests {
    use agentic_core::code::CancelFlag;
    use agentic_linux::code::execute_python;
    use agentic_linux::sandbox::{Availability, SandboxMode, resolve_mode};
    use tempfile::tempdir;

    #[test]
    fn auto_sandbox_selects_seatbelt_on_macos() {
        let avail = Availability::probe();
        assert!(avail.seatbelt);
        assert_eq!(resolve_mode("auto", avail).unwrap(), SandboxMode::Seatbelt);
    }

    #[test]
    fn seatbelt_executes_python_and_writes_workspace_file() {
        let work = tempdir().unwrap();
        let shared = tempdir().unwrap();
        let out = execute_python(
            SandboxMode::Seatbelt,
            work.path(),
            shared.path(),
            "open('hello.txt', 'w').write('ok-seatbelt')\nprint(6 * 7)",
            15,
            &CancelFlag::default(),
        );
        assert_eq!(out["status"], "success", "out={out}");
        assert!(out["stdout"].as_str().unwrap_or("").contains("42"));
        assert_eq!(std::fs::read_to_string(work.path().join("hello.txt")).unwrap(), "ok-seatbelt");
    }

    #[test]
    fn seatbelt_denies_reading_user_documents_outside_workspace() {
        let work = tempdir().unwrap();
        let shared = tempdir().unwrap();
        let outside = tempdir().unwrap();
        let secret = outside.path().join("secret.txt");
        std::fs::write(&secret, "top-secret").unwrap();
        let code = format!("print(open({:?}).read())", secret.to_string_lossy());
        let out = execute_python(
            SandboxMode::Seatbelt,
            work.path(),
            shared.path(),
            &code,
            15,
            &CancelFlag::default(),
        );
        assert_eq!(out["status"], "error", "out={out}");
        assert!(!out["stdout"].as_str().unwrap_or("").contains("top-secret"));
    }
}
