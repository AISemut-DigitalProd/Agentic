use std::fs;

use super::atomic_write::write_atomically;
use super::workspace::FileTools;

const READ_LIMIT_BYTES: usize = 12_000;
const READ_TRUNCATED: &str = "… (truncated at 12 KB)\n";

impl FileTools {
    pub fn read_file(
        &self,
        path: &str,
        start_line: Option<usize>,
        end_line: Option<usize>,
    ) -> Result<String, String> {
        self.read_file_inner(None, path, start_line, end_line)
    }

    pub fn read_file_as(
        &self,
        agent: &str,
        path: &str,
        start_line: Option<usize>,
        end_line: Option<usize>,
    ) -> Result<String, String> {
        self.read_file_inner(Some(agent), path, start_line, end_line)
    }

    fn read_file_inner(
        &self,
        agent: Option<&str>,
        path: &str,
        start_line: Option<usize>,
        end_line: Option<usize>,
    ) -> Result<String, String> {
        let target = self.resolve_workspace(path)?;
        let text = fs::read_to_string(&target)
            .map_err(|error| format!("Failed to read {path}: {error}"))?;
        if let Some(agent) = agent {
            self.file_state.record_read(agent, &target);
        }
        let lines: Vec<&str> = text.lines().collect();
        let start = start_line.unwrap_or(1).saturating_sub(1).min(lines.len());
        let end = end_line.unwrap_or(lines.len()).min(lines.len());
        if start >= end {
            return Ok(String::new());
        }
        let mut out = String::new();
        for (offset, line) in lines[start..end].iter().enumerate() {
            out.push_str(&format!("{}: {}\n", start + offset + 1, line));
            if out.len() > READ_LIMIT_BYTES {
                out.push_str(READ_TRUNCATED);
                break;
            }
        }
        Ok(out)
    }

    pub fn write_file(&self, path: &str, content: &str) -> Result<String, String> {
        self.write_file_inner(None, path, content)
    }

    pub fn write_file_as(&self, agent: &str, path: &str, content: &str) -> Result<String, String> {
        self.write_file_inner(Some(agent), path, content)
    }

    fn write_file_inner(
        &self,
        agent: Option<&str>,
        path: &str,
        content: &str,
    ) -> Result<String, String> {
        let target = self.resolve_workspace(path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let write = || {
            write_atomically(&target, content.as_bytes())
                .map_err(|error| format!("Failed to write {path}: {error}"))
        };
        match agent {
            Some(agent) => self.file_state.guarded_write(agent, &target, write)?,
            None => write()?,
        }
        Ok(format!(
            "Saved {} ({} bytes)",
            target.display(),
            content.len()
        ))
    }

    pub fn patch_file(
        &self,
        path: &str,
        target_text: &str,
        replacement: &str,
    ) -> Result<String, String> {
        self.patch_file_inner(None, path, target_text, replacement)
    }

    pub fn patch_file_as(
        &self,
        agent: &str,
        path: &str,
        target_text: &str,
        replacement: &str,
    ) -> Result<String, String> {
        self.patch_file_inner(Some(agent), path, target_text, replacement)
    }

    fn patch_file_inner(
        &self,
        agent: Option<&str>,
        path: &str,
        target_text: &str,
        replacement: &str,
    ) -> Result<String, String> {
        let target = self.resolve_workspace(path)?;
        let patch = || -> Result<(usize, usize), String> {
            let old = fs::read_to_string(&target)
                .map_err(|error| format!("Failed to read {path}: {error}"))?;
            if target_text.is_empty() || !old.contains(target_text) {
                return Err(format!("Target text not found in {path}."));
            }
            let new = old.replacen(target_text, replacement, 1);
            write_atomically(&target, new.as_bytes())
                .map_err(|error| format!("Failed to write {path}: {error}"))?;
            Ok((old.len(), new.len()))
        };
        let (old_len, new_len) = match agent {
            Some(agent) => self.file_state.guarded_write(agent, &target, patch)?,
            None => patch()?,
        };
        Ok(format!("Patched {path} ({old_len} -> {new_len} bytes)"))
    }
}
