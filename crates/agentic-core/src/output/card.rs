use serde::{Deserialize, Serialize};

pub const ARTIFACT_SCHEME_BASE: &str = "agentic-artifact://localhost/";
const DEFAULT_SLUG: &str = "artifact";
const FIRST_REVISION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentOutput {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub url: String,
    pub path: String,
    pub summary: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default = "first_revision")]
    pub revision: u32,
}

fn first_revision() -> u32 {
    FIRST_REVISION
}

pub fn normalize_output_slug(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.trim().to_lowercase().chars() {
        let mapped = if c.is_alphanumeric() || c == '_' {
            c
        } else {
            '-'
        };
        if mapped == '-' && out.ends_with('-') {
            continue;
        }
        out.push(mapped);
    }
    let slug = out.trim_matches('-');
    if slug.is_empty() {
        DEFAULT_SLUG.into()
    } else {
        slug.into()
    }
}

pub fn upsert_output(outputs: &mut Vec<AgentOutput>, mut output: AgentOutput) -> AgentOutput {
    output.slug = slug_of(&output);
    let existing = outputs
        .iter_mut()
        .find(|current| slug_of(current) == output.slug);
    match existing {
        Some(current) => {
            output.id = current.id.clone();
            output.revision = current.revision.max(FIRST_REVISION) + 1;
            *current = output.clone();
        }
        None => {
            output.revision = FIRST_REVISION;
            outputs.push(output.clone());
        }
    }
    output
}

pub fn remove_output(outputs: &mut Vec<AgentOutput>, id: &str) -> Option<AgentOutput> {
    let index = outputs.iter().position(|output| output.id == id)?;
    Some(outputs.remove(index))
}

fn slug_of(output: &AgentOutput) -> String {
    let source = if output.slug.trim().is_empty() {
        &output.title
    } else {
        &output.slug
    };
    normalize_output_slug(source)
}
