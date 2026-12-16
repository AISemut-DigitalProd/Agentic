use std::fs::File;
use std::io::Read;
use std::path::Path;

pub const HEADER_BYTES: u64 = 4096;
const FRONTMATTER_FENCE: &str = "---";
const DESCRIPTION_KEY: &str = "description:";
const TAGS_KEY: &str = "tags:";
const FALLBACK_DESCRIPTION_CHARS: usize = 200;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SkillHeader {
    pub description: String,
    pub tags: Vec<String>,
    pub headings: Vec<String>,
    pub body: String,
}

pub fn read_skill_header(path: &Path) -> SkillHeader {
    let mut buffer = Vec::new();
    if let Ok(file) = File::open(path) {
        let _ = file.take(HEADER_BYTES).read_to_end(&mut buffer);
    }
    parse_header(&String::from_utf8_lossy(&buffer))
}

pub fn parse_header(text: &str) -> SkillHeader {
    let mut header = SkillHeader {
        body: text.to_lowercase(),
        ..SkillHeader::default()
    };
    let mut in_front = false;
    for line in text.lines().map(str::trim) {
        if line == FRONTMATTER_FENCE {
            in_front = !in_front;
        } else if in_front {
            read_front_line(&mut header, line);
        } else if let Some(heading) = line.strip_prefix("## ").or_else(|| line.strip_prefix("# ")) {
            header.headings.push(heading.trim().to_string());
        }
    }
    if header.description.is_empty() {
        header.description = fallback_description(text);
    }
    header
}

fn read_front_line(header: &mut SkillHeader, line: &str) {
    if let Some(value) = line.strip_prefix(DESCRIPTION_KEY) {
        header.description = value.trim().trim_matches('"').to_string();
    } else if let Some(value) = line.strip_prefix(TAGS_KEY) {
        header.tags = value
            .trim()
            .trim_matches(['[', ']'])
            .split(',')
            .map(|tag| tag.trim().trim_matches('"').to_string())
            .filter(|tag| !tag.is_empty())
            .collect();
    }
}

fn fallback_description(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && *line != FRONTMATTER_FENCE && !line.starts_with('#'))
        .unwrap_or_default()
        .chars()
        .take(FALLBACK_DESCRIPTION_CHARS)
        .collect()
}
