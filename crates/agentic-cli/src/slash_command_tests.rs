use std::fs;
use std::path::Path;

use agentic_core::project_trust::{PROJECT_COMMANDS_DIR, ProjectTrust};
use agentic_core::settings::AppPaths;

use crate::args::{Command, parse};
use crate::slash_command::{NO_COMMANDS, expand_task, run_commands};

fn write_command(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(format!("{name}.md")), body).unwrap();
}

#[test]
fn commands_arguments_parse() {
    let words = vec!["commands".to_string()];
    assert_eq!(parse(&words), Ok(Command::Commands));
    assert!(parse(&["commands".to_string(), "x".to_string()]).is_err());
}

#[test]
fn global_command_expands_the_task() {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    write_command(&paths.commands_dir(), "fix", "Fix: $ARGUMENTS");
    assert_eq!(
        expand_task(&paths, None, "/fix the login bug"),
        "Fix: the login bug"
    );
    assert_eq!(
        expand_task(&paths, None, "/other the login bug"),
        "/other the login bug"
    );
    assert_eq!(expand_task(&paths, None, "do work"), "do work");
}

#[test]
fn project_commands_need_a_trusted_project() {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    let project = tempfile::tempdir().unwrap();
    write_command(
        &project.path().join(PROJECT_COMMANDS_DIR),
        "ship",
        "Ship it",
    );
    assert_eq!(expand_task(&paths, Some(project.path()), "/ship"), "/ship");
    ProjectTrust::for_paths(&paths)
        .trust(project.path())
        .unwrap();
    assert_eq!(
        expand_task(&paths, Some(project.path()), "/ship"),
        "Ship it"
    );
}

#[test]
fn listing_shows_names_with_scope() {
    let app = tempfile::tempdir().unwrap();
    let paths = AppPaths::at(app.path());
    assert_eq!(run_commands(&paths, None), NO_COMMANDS);
    write_command(&paths.commands_dir(), "fix", "Fix");
    assert_eq!(run_commands(&paths, None), "/fix\tglobal");
}
