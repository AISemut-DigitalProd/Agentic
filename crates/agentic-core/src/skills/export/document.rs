use crate::skills::header::parse_header;

const FRONTMATTER_FENCE: &str = "---";
const NAME_KEY: &str = "name:";

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SkillDocument {
    pub name: String,
    pub description: String,
    pub body: String,
}

pub fn parse_skill_document(text: &str) -> SkillDocument {
    let (front, body) = split_front_matter(text);
    SkillDocument {
        name: read_name(front),
        description: parse_header(text).description,
        body: body.trim().to_string(),
    }
}

pub fn render_skill_document(document: &SkillDocument) -> String {
    let description = document
        .description
        .replace(['\n', '\r'], " ")
        .replace('"', "'");
    format!(
        "{FRONTMATTER_FENCE}\nname: {}\ndescription: \"{}\"\n{FRONTMATTER_FENCE}\n\n{}\n",
        document.name,
        description.trim(),
        document.body.trim()
    )
}

fn split_front_matter(text: &str) -> (&str, &str) {
    let Some(rest) = text.trim_start().strip_prefix(FRONTMATTER_FENCE) else {
        return ("", text);
    };
    let rest = rest.trim_start_matches(['\r', '\n']);
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim() == FRONTMATTER_FENCE {
            return (&rest[..offset], &rest[offset + line.len()..]);
        }
        offset += line.len();
    }
    ("", text)
}

fn read_name(front: &str) -> String {
    front
        .lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix(NAME_KEY))
        .map(|value| value.trim().trim_matches(['"', '\'']).to_string())
        .unwrap_or_default()
}
