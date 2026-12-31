use std::path::Path;

use agentic_core::project_trust::{ProjectGate, ProjectTrust};
use agentic_core::settings::AppPaths;
use agentic_core::slash_commands::CommandLibrary;

pub const NO_COMMANDS: &str = "no custom commands";

fn command_library(paths: &AppPaths, folder: Option<&Path>) -> CommandLibrary {
    let project_dir = folder.and_then(|folder| {
        ProjectGate::resolve(&ProjectTrust::for_paths(paths), folder).commands_dir()
    });
    CommandLibrary::new(paths.commands_dir(), project_dir)
}

pub fn expand_task(paths: &AppPaths, folder: Option<&Path>, task: &str) -> String {
    command_library(paths, folder).expand(task)
}

pub fn run_commands(paths: &AppPaths, folder: Option<&Path>) -> String {
    let lines: Vec<String> = command_library(paths, folder)
        .entries()
        .iter()
        .map(|entry| format!("/{}\t{}", entry.name, entry.scope.label()))
        .collect();
    match lines.is_empty() {
        true => NO_COMMANDS.to_string(),
        false => lines.join("\n"),
    }
}
