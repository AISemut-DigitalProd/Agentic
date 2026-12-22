use agentic_core::checkpoint::{CliGit, ShadowCheckpoints};
use agentic_core::settings::AppPaths;

pub fn shadow_checkpoints(paths: &AppPaths) -> ShadowCheckpoints {
    ShadowCheckpoints::new(paths.shadow_dir(), paths.workspace_dir(), Box::new(CliGit))
}
