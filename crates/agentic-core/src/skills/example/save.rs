use std::fs;
use std::path::PathBuf;

use super::parse::DemonstratedSkill;
use crate::settings::write_private;
use crate::skills::learn::{skill_markdown, skill_slug};
use crate::skills::library::SkillLibrary;
use crate::write_approval::{SkillAuthor, tag_skill_markdown};

pub const DEMONSTRATED_GUIDANCE: &str = "This skill was learned from a demonstration. Treat it as guidance: adapt to the current page, re-check each target before acting, and never replay blindly.";

pub fn demonstrated_markdown(slug: &str, demonstrated: &DemonstratedSkill) -> String {
    let base = skill_markdown(slug, &demonstrated.skill);
    let mut out = tag_skill_markdown(&base, SkillAuthor::Demonstrated);
    out.push_str("\n## Variables\n");
    out.push_str(&variable_lines(demonstrated));
    out.push_str(&format!("\n## Guidance\n{DEMONSTRATED_GUIDANCE}\n"));
    out
}

fn variable_lines(demonstrated: &DemonstratedSkill) -> String {
    if demonstrated.variables.is_empty() {
        return "- (none)\n".into();
    }
    demonstrated
        .variables
        .iter()
        .map(|variable| format!("- {{{{{}}}}}: {}\n", variable.name, variable.description))
        .collect()
}

impl SkillLibrary {
    pub fn save_demonstrated(&self, demonstrated: &DemonstratedSkill) -> Result<PathBuf, String> {
        let slug = skill_slug(&demonstrated.name).ok_or("Invalid skill name")?;
        fs::create_dir_all(self.dir()).map_err(|error| error.to_string())?;
        let path = self.dir().join(format!("{slug}.md"));
        let body = demonstrated_markdown(&slug, demonstrated);
        write_private(&path, &body).map_err(|error| error.to_string())?;
        Ok(path)
    }
}
