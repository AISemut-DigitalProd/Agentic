use crate::skills::parse_header;

const FALLBACK_DESCRIPTION: &str = "no description";

pub enum SkillWrite<'a> {
    Create {
        name: &'a str,
        content: &'a str,
    },
    Edit {
        name: &'a str,
        content: &'a str,
    },
    Patch {
        name: &'a str,
        old: &'a str,
        new: &'a str,
    },
    WriteFile {
        name: &'a str,
        path: &'a str,
    },
    RemoveFile {
        name: &'a str,
        path: &'a str,
    },
    Delete {
        name: &'a str,
    },
}

fn describe(content: &str) -> String {
    let description = parse_header(content).description;
    let description = if description.is_empty() {
        FALLBACK_DESCRIPTION.to_string()
    } else {
        description
    };
    format!("{description} ({} bytes)", content.len())
}

impl SkillWrite<'_> {
    pub fn action(&self) -> &'static str {
        match self {
            SkillWrite::Create { .. } => "create",
            SkillWrite::Edit { .. } => "edit",
            SkillWrite::Patch { .. } => "patch",
            SkillWrite::WriteFile { .. } => "write_file",
            SkillWrite::RemoveFile { .. } => "remove_file",
            SkillWrite::Delete { .. } => "delete",
        }
    }

    pub fn gist(&self) -> String {
        match self {
            SkillWrite::Create { name, content } => {
                format!("create skill '{name}': {}", describe(content))
            }
            SkillWrite::Edit { name, content } => {
                format!("edit skill '{name}': {}", describe(content))
            }
            SkillWrite::Patch { name, old, new } => format!(
                "patch skill '{name}': +{}/-{} lines",
                new.lines().count(),
                old.lines().count()
            ),
            SkillWrite::WriteFile { name, path } => {
                format!("write file '{path}' in skill '{name}'")
            }
            SkillWrite::RemoveFile { name, path } => {
                format!("remove file '{path}' from skill '{name}'")
            }
            SkillWrite::Delete { name } => format!("delete skill '{name}'"),
        }
    }
}
