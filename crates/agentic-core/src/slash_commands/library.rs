use std::fs;
use std::path::{Path, PathBuf};

use super::name::is_valid_command_name;

const COMMAND_EXTENSION: &str = "md";
const COMMAND_PREFIX: char = '/';
const ARGUMENTS_PLACEHOLDER: &str = "$ARGUMENTS";
const ARGUMENTS_SEPARATOR: &str = "\n\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandScope {
    Project,
    Global,
}

impl CommandScope {
    pub fn label(self) -> &'static str {
        match self {
            CommandScope::Project => "project",
            CommandScope::Global => "global",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEntry {
    pub name: String,
    pub path: PathBuf,
    pub scope: CommandScope,
}

#[derive(Debug, Clone)]
pub struct CommandLibrary {
    global_dir: PathBuf,
    project_dir: Option<PathBuf>,
}

impl CommandLibrary {
    pub fn new(global_dir: PathBuf, project_dir: Option<PathBuf>) -> Self {
        Self {
            global_dir,
            project_dir,
        }
    }

    pub fn entries(&self) -> Vec<CommandEntry> {
        let mut entries = self
            .project_dir
            .iter()
            .flat_map(|dir| entries_in(dir, CommandScope::Project))
            .collect::<Vec<_>>();
        for entry in entries_in(&self.global_dir, CommandScope::Global) {
            if !entries.iter().any(|known| known.name == entry.name) {
                entries.push(entry);
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        entries
    }

    pub fn expand(&self, task: &str) -> String {
        let trimmed = task.trim_start();
        let (first, arguments) = trimmed
            .split_once(char::is_whitespace)
            .unwrap_or((trimmed, ""));
        let Some(name) = first.strip_prefix(COMMAND_PREFIX) else {
            return task.to_string();
        };
        let Some(template) = self.template(name) else {
            return task.to_string();
        };
        fill_arguments(&template, arguments.trim())
    }

    fn template(&self, name: &str) -> Option<String> {
        if !is_valid_command_name(name) {
            return None;
        }
        self.entries()
            .into_iter()
            .find(|entry| entry.name == name)
            .and_then(|entry| fs::read_to_string(entry.path).ok())
    }
}

fn fill_arguments(template: &str, arguments: &str) -> String {
    if template.contains(ARGUMENTS_PLACEHOLDER) {
        return template.replace(ARGUMENTS_PLACEHOLDER, arguments);
    }
    if arguments.is_empty() {
        return template.to_string();
    }
    format!("{}{ARGUMENTS_SEPARATOR}{arguments}", template.trim_end())
}

fn entries_in(dir: &Path, scope: CommandScope) -> Vec<CommandEntry> {
    let Ok(items) = fs::read_dir(dir) else {
        return Vec::new();
    };
    items
        .flatten()
        .map(|item| item.path())
        .filter(|path| path.is_file())
        .filter(|path| path.extension().is_some_and(|ext| ext == COMMAND_EXTENSION))
        .filter_map(|path| {
            let name = path.file_stem()?.to_str()?.to_string();
            is_valid_command_name(&name).then_some(CommandEntry { name, path, scope })
        })
        .collect()
}
