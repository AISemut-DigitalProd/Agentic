mod document;
mod scrub;

use std::fs;
use std::path::{Path, PathBuf};

pub use document::{SkillDocument, parse_skill_document, render_skill_document};
pub use scrub::{EMAIL_MASK, HOME_MASK, PHONE_MASK, VALUE_MASK, scrub_for_export};

use super::learn::skill_slug;
use super::library::{NESTED_SKILL_FILE, SkillLibrary};
use crate::settings::write_private;

pub fn export_document(name: &str, source_markdown: &str) -> Result<(String, String), String> {
    let slug = skill_slug(name).ok_or("Invalid skill name")?;
    let parsed = parse_skill_document(source_markdown);
    let document = SkillDocument {
        name: slug.clone(),
        description: scrub_for_export(&parsed.description),
        body: scrub_for_export(&parsed.body),
    };
    Ok((slug, render_skill_document(&document)))
}

impl SkillLibrary {
    pub fn export_skill(&self, name: &str, destination: &Path) -> Result<PathBuf, String> {
        let entry = self.find(name).ok_or("Skill not found")?;
        let source = fs::read_to_string(&entry.path).map_err(|error| error.to_string())?;
        let (slug, markdown) = export_document(&entry.name, &source)?;
        let folder = destination.join(slug);
        fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
        let path = folder.join(NESTED_SKILL_FILE);
        write_private(&path, &markdown).map_err(|error| error.to_string())?;
        Ok(path)
    }
}
