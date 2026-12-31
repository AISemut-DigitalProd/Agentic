use std::path::Path;

use super::project::{PERSONALITY_FILENAME, load_personality_block};
use crate::files::HINT_FILENAME;
use crate::project_trust::ProjectGate;
use crate::safety::append_threat_warning;

const BLOCK_GAP: &str = "\n\n";

pub fn compose_context(project: &ProjectGate, agent_config_dir: &Path, extra: &str) -> String {
    [
        load_personality_block(agent_config_dir).map(|block| flagged(block, PERSONALITY_FILENAME)),
        project
            .context_block()
            .map(|block| flagged(block, HINT_FILENAME)),
        Some(extra.to_string()),
    ]
    .into_iter()
    .flatten()
    .filter(|block| !block.trim().is_empty())
    .collect::<Vec<_>>()
    .join(BLOCK_GAP)
}

fn flagged(mut block: String, label: &str) -> String {
    append_threat_warning(&mut block, label);
    block
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context_files::{PERSONALITY_HEADER, PROJECT_HEADER};
    use crate::project_trust::ProjectTrust;
    use crate::settings::AppPaths;

    fn trusted_gate(folder: &Path) -> ProjectGate {
        let trust = ProjectTrust::for_paths(&AppPaths::at(folder));
        trust.trust(folder).unwrap();
        ProjectGate::resolve(&trust, folder)
    }

    #[test]
    fn joins_personality_project_and_extra() {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("AGENTS.md"), "pakai bahasa santai").unwrap();
        std::fs::write(root.path().join("SOUL.md"), "ramah").unwrap();
        let out = compose_context(&trusted_gate(root.path()), root.path(), "EXTRA");
        assert!(out.starts_with(PERSONALITY_HEADER));
        assert!(out.contains(PROJECT_HEADER));
        assert!(out.ends_with("EXTRA"));
    }

    #[test]
    fn returns_extra_when_no_files() {
        let root = tempfile::tempdir().unwrap();
        let gate = trusted_gate(root.path());
        assert_eq!(compose_context(&gate, root.path(), "X"), "X");
    }
}
