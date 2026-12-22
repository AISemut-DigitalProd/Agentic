use super::types::WriteOrigin;

pub const PROVENANCE_KEY: &str = "provenance";
const FRONTMATTER_FENCE: &str = "---";
const AGENT_MADE: &str = "agent-made";
const USER_REQUESTED: &str = "user-requested";
const IMPORTED: &str = "imported";
const DEMONSTRATED: &str = "dicontohkan";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillAuthor {
    AgentMade,
    UserRequested,
    Imported,
    Demonstrated,
}

impl SkillAuthor {
    pub fn label(self) -> &'static str {
        match self {
            SkillAuthor::AgentMade => AGENT_MADE,
            SkillAuthor::UserRequested => USER_REQUESTED,
            SkillAuthor::Imported => IMPORTED,
            SkillAuthor::Demonstrated => DEMONSTRATED,
        }
    }
}

pub fn author_for(origin: WriteOrigin) -> SkillAuthor {
    if origin.is_background() {
        SkillAuthor::AgentMade
    } else {
        SkillAuthor::UserRequested
    }
}

pub fn is_unattended_review(origin: WriteOrigin, review_attended: bool) -> bool {
    origin.is_background() && !review_attended
}

pub fn tag_skill_markdown(markdown: &str, author: SkillAuthor) -> String {
    let tag = format!("{PROVENANCE_KEY}: {}", author.label());
    let Some(rest) = markdown.strip_prefix(FRONTMATTER_FENCE) else {
        return format!("{FRONTMATTER_FENCE}\n{tag}\n{FRONTMATTER_FENCE}\n{markdown}");
    };
    let rest = rest.trim_start_matches('\n');
    let kept: Vec<&str> = rest
        .lines()
        .scan(true, |inside, line| {
            if line.trim() == FRONTMATTER_FENCE {
                *inside = false;
            }
            Some((*inside, line))
        })
        .filter(|(inside, line)| !(*inside && line.starts_with(&format!("{PROVENANCE_KEY}:"))))
        .map(|(_, line)| line)
        .collect();
    format!("{FRONTMATTER_FENCE}\n{tag}\n{}", kept.join("\n"))
}

pub fn is_agent_made_markdown(markdown: &str) -> bool {
    let tag = format!("{PROVENANCE_KEY}: {AGENT_MADE}");
    let Some(rest) = markdown.strip_prefix(FRONTMATTER_FENCE) else {
        return false;
    };
    rest.lines()
        .skip(1)
        .take_while(|line| line.trim() != FRONTMATTER_FENCE)
        .any(|line| line.trim() == tag)
}
