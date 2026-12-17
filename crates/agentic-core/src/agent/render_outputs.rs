use std::path::{Path, PathBuf};

use super::ports::{ActionExecutor, AgentUi, LlmPort};
use super::runtime::AgentRuntime;
use crate::output::{ARTIFACT_SCHEME_BASE, AgentOutput, remove_output, upsert_output};
use crate::settings::write_private;

pub const RENDER_UNAVAILABLE: &str = "no artifacts folder is configured";
const HTML_EXTENSION: &str = "html";

pub struct OutputDraft<'a> {
    pub slug: &'a str,
    pub title: &'a str,
    pub kind: &'a str,
    pub summary: &'a str,
    pub path: &'a Path,
}

impl<E: ActionExecutor, L: LlmPort, U: AgentUi> AgentRuntime<E, L, U> {
    pub fn outputs(&self) -> &[AgentOutput] {
        &self.outputs
    }

    pub fn delete_output(&mut self, id: &str) {
        if remove_output(&mut self.outputs, id).is_some() {
            self.ui.output_removed(id);
        }
    }

    pub(super) fn artifact_file(&self, slug: &str) -> Result<PathBuf, String> {
        let dir = self
            .files
            .as_ref()
            .map(|files| files.artifacts.clone())
            .ok_or(RENDER_UNAVAILABLE)?;
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        Ok(dir.join(format!("{slug}.{HTML_EXTENSION}")))
    }

    pub(super) fn write_artifact(&self, path: &Path, html: &str) -> Result<(), String> {
        write_private(path, html).map_err(|error| error.to_string())
    }

    pub(super) fn publish_output(&mut self, draft: OutputDraft<'_>) -> u32 {
        let output = AgentOutput {
            id: format!("out-{}", draft.slug),
            title: draft.title.to_string(),
            kind: draft.kind.to_string(),
            url: format!("{ARTIFACT_SCHEME_BASE}{}.{HTML_EXTENSION}", draft.slug),
            path: draft.path.to_string_lossy().into_owned(),
            summary: draft.summary.to_string(),
            slug: draft.slug.to_string(),
            revision: 1,
        };
        let output = upsert_output(&mut self.outputs, output);
        self.ui
            .output(&serde_json::to_value(&output).unwrap_or_default());
        output.revision
    }
}
