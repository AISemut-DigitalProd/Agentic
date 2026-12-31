use std::path::Path;

use serde::Deserialize;

use super::glob::glob_match;

const MATCH_ANYTHING: &str = "*";

fn match_anything() -> String {
    MATCH_ANYTHING.to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEffect {
    Deny,
    Ask,
    Allow,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PatternRule {
    pub tool: String,
    #[serde(rename = "match", default = "match_anything")]
    pub pattern: String,
}

impl PatternRule {
    fn covers(&self, tool: &str, subject: &str) -> bool {
        glob_match(&self.tool, tool) && glob_match(&self.pattern, subject)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PermissionRules {
    #[serde(default)]
    pub deny: Vec<PatternRule>,
    #[serde(default)]
    pub ask: Vec<PatternRule>,
    #[serde(default)]
    pub allow: Vec<PatternRule>,
}

impl PermissionRules {
    pub fn load(path: &Path) -> Self {
        match std::fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_else(|_| Self::ask_for_everything()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(_) => Self::ask_for_everything(),
        }
    }

    fn ask_for_everything() -> Self {
        Self {
            ask: vec![PatternRule {
                tool: MATCH_ANYTHING.to_string(),
                pattern: MATCH_ANYTHING.to_string(),
            }],
            ..Self::default()
        }
    }

    pub fn effect(&self, tool: &str, subject: &str) -> Option<RuleEffect> {
        [
            (&self.deny, RuleEffect::Deny),
            (&self.ask, RuleEffect::Ask),
            (&self.allow, RuleEffect::Allow),
        ]
        .into_iter()
        .find(|(rules, _)| rules.iter().any(|rule| rule.covers(tool, subject)))
        .map(|(_, effect)| effect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> PermissionRules {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn deny_wins_over_ask_and_allow() {
        let rules = parse(
            r#"{"deny":[{"tool":"run_script","match":"rm -rf *"}],
                "ask":[{"tool":"run_script","match":"rm *"}],
                "allow":[{"tool":"run_script"}]}"#,
        );
        assert_eq!(
            rules.effect("run_script", "rm -rf /"),
            Some(RuleEffect::Deny)
        );
        assert_eq!(rules.effect("run_script", "rm a"), Some(RuleEffect::Ask));
        assert_eq!(rules.effect("run_script", "ls"), Some(RuleEffect::Allow));
        assert_eq!(rules.effect("write_file", "x"), None);
    }

    #[test]
    fn a_missing_file_means_no_rules() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            PermissionRules::load(&dir.path().join("none.json")),
            PermissionRules::default()
        );
    }

    #[test]
    fn a_broken_file_asks_for_every_action() {
        let dir = tempfile::tempdir().unwrap();
        let broken = dir.path().join("broken.json");
        std::fs::write(&broken, "{").unwrap();
        let rules = PermissionRules::load(&broken);
        assert_eq!(rules.effect("run_script", "ls"), Some(RuleEffect::Ask));
    }
}
