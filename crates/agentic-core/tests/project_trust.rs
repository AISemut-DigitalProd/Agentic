use std::fs;

use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::settings::AppPaths;
use tempfile::TempDir;

fn project_with_files() -> TempDir {
    let project = TempDir::new().unwrap();
    fs::write(project.path().join("AGENTS.md"), "project rules").unwrap();
    fs::create_dir_all(project.path().join(".agentic")).unwrap();
    fs::write(project.path().join(".agentic/shell-hooks.json"), "{}").unwrap();
    project
}

fn trust_store() -> (TempDir, ProjectTrust) {
    let app = TempDir::new().unwrap();
    let trust = ProjectTrust::for_paths(&AppPaths::at(app.path()));
    (app, trust)
}

#[test]
fn untrusted_folder_skips_project_items_and_explains() {
    let project = project_with_files();
    let (_app, trust) = trust_store();
    let gate = ProjectGate::resolve(&trust, project.path());
    assert!(!gate.is_trusted());
    assert!(gate.context_block().is_none());
    assert!(gate.hooks_file().is_none());
    let notice = gate.notice().unwrap();
    assert!(notice.contains("AGENTS.md"));
    assert!(notice.contains("agentic trust"));
    assert_eq!(notice.lines().count(), 1);
}

#[test]
fn trusting_a_folder_loads_its_items_and_survives_reload() {
    let project = project_with_files();
    let (app, trust) = trust_store();
    trust.trust(project.path()).unwrap();
    let reloaded = ProjectTrust::for_paths(&AppPaths::at(app.path()));
    let gate = ProjectGate::resolve(&reloaded, project.path());
    assert!(gate.is_trusted());
    assert!(gate.context_block().unwrap().contains("project rules"));
    assert!(gate.hooks_file().is_some());
    assert!(gate.notice().is_none());
}

#[test]
fn folder_without_project_items_gives_no_notice() {
    let project = TempDir::new().unwrap();
    let (_app, trust) = trust_store();
    assert!(
        ProjectGate::resolve(&trust, project.path())
            .notice()
            .is_none()
    );
}

#[test]
fn app_data_folders_are_always_trusted() {
    let (app, trust) = trust_store();
    let inside = AppPaths::at(app.path()).data_dir.join("workspace");
    fs::create_dir_all(&inside).unwrap();
    assert!(trust.is_trusted(&inside));
}

#[test]
fn trusting_a_missing_folder_fails() {
    let (app, trust) = trust_store();
    assert!(trust.trust(&app.path().join("missing")).is_err());
}
