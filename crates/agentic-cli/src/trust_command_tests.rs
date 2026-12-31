use agentic_core::project_trust::ProjectTrust;
use agentic_core::settings::AppPaths;

use crate::trust_command::run_trust;

#[test]
fn trust_records_the_folder() {
    let app = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    let message = run_trust(&paths, project.path().to_str()).unwrap();
    assert!(message.starts_with("trusted "));
    assert!(ProjectTrust::for_paths(&paths).is_trusted(project.path()));
}

#[test]
fn trust_rejects_a_missing_folder() {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    assert!(run_trust(&paths, Some("/definitely/not/here")).is_err());
}
