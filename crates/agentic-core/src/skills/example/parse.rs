use serde_json::Value;

use crate::agent::extract_json;
use crate::skills::learn::LearnedSkill;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillVariable {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemonstratedSkill {
    pub name: String,
    pub skill: LearnedSkill,
    pub variables: Vec<SkillVariable>,
}

pub fn parse_skill_answer(answer: &str) -> Result<DemonstratedSkill, String> {
    let json = extract_json(answer).ok_or("The answer contained no JSON")?;
    let name = text(&json["name"]);
    if name.is_empty() {
        return Err("The skill has no name".into());
    }
    let steps = strings(&json["steps"]);
    if steps.is_empty() {
        return Err("The skill has no steps".into());
    }
    Ok(DemonstratedSkill {
        name,
        skill: LearnedSkill {
            description: text(&json["description"]),
            tags: strings(&json["tags"]),
            steps,
            verification: text(&json["success_check"]),
            pitfalls: Vec::new(),
        },
        variables: variables(&json["variables"]),
    })
}

fn variables(value: &Value) -> Vec<SkillVariable> {
    let Some(list) = value.as_array() else {
        return Vec::new();
    };
    list.iter()
        .map(|item| SkillVariable {
            name: text(&item["name"]),
            description: text(&item["description"]),
        })
        .filter(|variable| !variable.name.is_empty())
        .collect()
}

fn strings(value: &Value) -> Vec<String> {
    let Some(list) = value.as_array() else {
        return Vec::new();
    };
    list.iter()
        .map(text)
        .filter(|item| !item.is_empty())
        .collect()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_string()
}
