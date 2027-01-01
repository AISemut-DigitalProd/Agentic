use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn sync_script_path() -> PathBuf {
    if let Ok(custom) = std::env::var("OBSIDIAN_SYNC_SCRIPT")
        && !custom.trim().is_empty()
    {
        return PathBuf::from(custom.trim());
    }
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home)
        .join(".agents")
        .join("skills")
        .join("obsidian-memory-hub")
        .join("scripts")
        .join("obsidian_sync.py")
}

pub fn run_obsidian_sync(vault: &Path) -> Result<String, String> {
    let script = sync_script_path();
    if !script.is_file() {
        return Ok(format!(
            "Vault ready at {} (obsidian_sync.py not installed; native Rust sync active).",
            vault.display()
        ));
    }
    let output = Command::new("python3")
        .arg(&script)
        .arg("sync")
        .env("OBSIDIAN_VAULT_PATH", vault)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to run obsidian_sync.py: {e}"))?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        Ok(if stdout.is_empty() {
            "Obsidian cross-agent sync completed.".into()
        } else {
            stdout.lines().rev().take(3).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" · ")
        })
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
