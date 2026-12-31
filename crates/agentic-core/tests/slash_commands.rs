use std::fs;
use std::path::Path;

use agentic_core::project_trust::{PROJECT_COMMANDS_DIR, ProjectGate, ProjectTrust};
use agentic_core::settings::AppPaths;
use agentic_core::slash_commands::{CommandLibrary, CommandScope, is_valid_command_name};
use tempfile::TempDir;

fn write_command(dir: &Path, name: &str, body: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(format!("{name}.md")), body).unwrap();
}

fn global_library() -> (TempDir, CommandLibrary) {
    let data = TempDir::new().unwrap();
    let dir = AppPaths::at(data.path()).commands_dir();
    write_command(&dir, "review", "Review this: $ARGUMENTS. Be brief.");
    write_command(&dir, "status", "Summarize the repository status.");
    (data, CommandLibrary::new(dir, None))
}

#[test]
fn names_allow_only_lowercase_digits_dash_and_underscore() {
    assert!(is_valid_command_name("code-review_2"));
    assert!(!is_valid_command_name(""));
    assert!(!is_valid_command_name("Review"));
    assert!(!is_valid_command_name("../etc/passwd"));
    assert!(!is_valid_command_name("a/b"));
    assert!(!is_valid_command_name("a b"));
}

#[test]
fn arguments_replace_the_placeholder() {
    let (_data, library) = global_library();
    assert_eq!(
        library.expand("/review src/main.rs now"),
        "Review this: src/main.rs now. Be brief."
    );
    assert_eq!(library.expand("/review"), "Review this: . Be brief.");
}

#[test]
fn arguments_are_appended_when_the_template_has_no_placeholder() {
    let (_data, library) = global_library();
    assert_eq!(
        library.expand("/status focus on tests"),
        "Summarize the repository status.\n\nfocus on tests"
    );
    assert_eq!(
        library.expand("/status"),
        "Summarize the repository status."
    );
}

#[test]
fn unknown_or_invalid_commands_pass_through() {
    let (_data, library) = global_library();
    assert_eq!(library.expand("/missing arg"), "/missing arg");
    assert_eq!(library.expand("/../secret"), "/../secret");
    assert_eq!(library.expand("plain /review task"), "plain /review task");
    assert_eq!(library.expand("/Review x"), "/Review x");
}

#[test]
fn entries_are_sorted_and_ignore_invalid_files() {
    let (data, library) = global_library();
    let dir = AppPaths::at(data.path()).commands_dir();
    write_command(&dir, "Bad Name", "x");
    fs::write(dir.join("notes.txt"), "x").unwrap();
    let names: Vec<String> = library.entries().into_iter().map(|e| e.name).collect();
    assert_eq!(names, ["review", "status"]);
}

#[test]
fn project_commands_load_only_when_trusted() {
    let app = TempDir::new().unwrap();
    let paths = AppPaths::at(app.path());
    let project = TempDir::new().unwrap();
    write_command(
        &project.path().join(PROJECT_COMMANDS_DIR),
        "review",
        "Project review",
    );
    write_command(&paths.commands_dir(), "review", "Global review");
    let trust = ProjectTrust::for_paths(&paths);

    let untrusted = ProjectGate::resolve(&trust, project.path());
    assert!(untrusted.commands_dir().is_none());

    trust.trust(project.path()).unwrap();
    let trusted = ProjectGate::resolve(&trust, project.path());
    let library = CommandLibrary::new(paths.commands_dir(), trusted.commands_dir());
    assert_eq!(library.expand("/review"), "Project review");
    assert_eq!(library.entries()[0].scope, CommandScope::Project);
}
