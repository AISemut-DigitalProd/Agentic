use std::fs;

use super::workspace::FileTools;

const READ_LIMIT_BYTES: usize = 12_000;
const READ_TRUNCATED: &str = "… (terpotong di 12 KB)\n";

impl FileTools {
    pub fn read_file(
        &self,
        path: &str,
        start_line: Option<usize>,
        end_line: Option<usize>,
    ) -> Result<String, String> {
        let target = self.resolve_workspace(path)?;
        let text = fs::read_to_string(&target)
            .map_err(|error| format!("Failed to read {path}: {error}"))?;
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
        let target = self.resolve_workspace(path)?;
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        fs::write(&target, content).map_err(|error| format!("Failed to write {path}: {error}"))?;
        Ok(format!(
            "Tersimpan {} ({} bytes)",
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
        let target = self.resolve_workspace(path)?;
        let old = fs::read_to_string(&target)
            .map_err(|error| format!("Failed to read {path}: {error}"))?;
        if target_text.is_empty() || !old.contains(target_text) {
            return Err(format!("Target text not found in {path}."));
        }
        let new = old.replacen(target_text, replacement, 1);
        fs::write(&target, &new).map_err(|error| format!("Failed to write {path}: {error}"))?;
        Ok(format!(
            "Patched {path} ({} -> {} bytes)",
            old.len(),
            new.len()
        ))
    }
}
